use std::{
    fmt::Debug,
    fs::File,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use log::warn;
use symphonia::{
    core::{
        codecs::audio::{
            AudioCodecId, AudioDecoder, AudioDecoderOptions,
            well_known::{CODEC_ID_ALAC, CODEC_ID_FLAC},
        },
        errors::Error as SymphoniaError,
        formats::{FormatOptions, FormatReader, TrackType, probe::Hint},
        io::{MediaSourceStream, MediaSourceStreamOptions},
        meta::MetadataOptions,
    },
    default::{get_codecs, get_probe},
};

/// Accepted codecs as that can be converted to PCM.
const ACCEPTED_CODEC: &[AudioCodecId] = &[CODEC_ID_FLAC, CODEC_ID_ALAC];

/// An opened audio file that gives its PCM one block at a time, as interleaved f32 samples.
pub struct Decoder {
    pub rate: u32,
    pub channels: usize,
    pub bits: Option<u32>,
    path: PathBuf,
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    block: Vec<f32>,
}

impl Debug for Decoder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Decoder")
            .field("path", &self.path)
            .field("rate", &self.rate)
            .field("channels", &self.channels)
            .field("bits", &self.bits)
            .finish_non_exhaustive()
    }
}

impl Decoder {
    /// Open an audio file and read its stream.
    /// The stream is not decoded yet, use `next_block()` to read its stream block.
    pub fn open(path: &Path) -> Result<Self> {
        // Open the file and create a media source stream
        let file =
            File::open(path).with_context(|| format!("failed to open {}", path.display()))?;
        let mss = MediaSourceStream::new(Box::new(file), MediaSourceStreamOptions::default());

        // Get the appropriate format reader based on the hint and media source
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }
        let format = get_probe()
            .probe(
                &hint,
                mss,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .context("unsupported or corrupt audio file")?;

        // Get the first track and its codec
        let track = format
            .default_track(TrackType::Audio)
            .context("no audio track found")?;
        let track_id = track.id;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .context("no codec is available for this track")?;

        // Check if this codec is supported
        if !ACCEPTED_CODEC.contains(&params.codec) {
            bail!("this codec is not supported (codec id {})", params.codec);
        }

        // Get more details of the track from its codec parameters
        let rate = params.sample_rate.context("unknown sample rate")?;
        let channels = params
            .channels
            .as_ref()
            .map(|c| c.count())
            .context("unknown channel count")?;
        let bits = params.bits_per_sample;

        let decoder = get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .context("unsupported codec")?;

        Ok(Self {
            rate,
            channels,
            bits,
            path: path.to_path_buf(),
            format,
            decoder,
            track_id,
            block: Vec::new(),
        })
    }

    /// Decode the next packet. `None` means the end of the file.
    /// The block is borrowed and will only valid until the next call to `next_block()`.
    pub fn next_block(&mut self) -> Result<Option<&[f32]>> {
        loop {
            let Some(packet) = self.format.next_packet().context("failed to read packet")? else {
                return Ok(None);
            };
            if packet.track_id != self.track_id {
                continue;
            }

            match self.decoder.decode(&packet) {
                Ok(audio) => {
                    self.block.clear();
                    audio.copy_to_vec_interleaved(&mut self.block);
                    return Ok(Some(&self.block));
                }
                Err(SymphoniaError::DecodeError(e)) => {
                    warn!("{}: skipping damaged packet: {e}", self.path.display())
                }
                Err(e) => return Err(e).context("failed to decode"),
            }
        }
    }
}
