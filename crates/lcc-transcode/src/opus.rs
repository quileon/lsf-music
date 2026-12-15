use std::path::Path;

use anyhow::{Context, Result, bail};
use log::{debug, warn};
use opusenc::{Comments, Encoder, MappingFamily};

use crate::{Transcoder, decoder::Decoder, metadata::Metadata};

/// ReplayGain aims at -18 LUFS, Opus R128 aims at -23, which is 5 dB lower.
const R128_OFFSET_DB: f64 = -5.0;

/// Corresponding ReplayGain tags that will be converted to Opus R128 tags
const GAINS: &[(&str, &str)] = &[
    ("REPLAYGAIN_TRACK_GAIN", "R128_TRACK_GAIN"),
    ("REPLAYGAIN_ALBUM_GAIN", "R128_ALBUM_GAIN"),
];

#[derive(Default)]
pub struct Opus {
    bitrate_kbps: Option<u32>,
}

impl Opus {
    pub fn new(bitrate_kbps: Option<u32>) -> Self {
        Self { bitrate_kbps }
    }
}

fn default_bitrate_kbps(channels: usize) -> u32 {
    match channels {
        1 => 64,
        2 => 128,
        6 => 256,
        8 => 450,
        n => {
            warn!("non-regular channel count {n}, using (64 * n) kbps");
            64 * n as u32
        }
    }
}

impl Transcoder for Opus {
    fn extension(&self) -> &str {
        "opus"
    }
    fn transcode(&self, input: &Path, output: &Path) -> Result<()> {
        // Step 1: Read the input.
        let mut decoder = Decoder::open(input)?;
        if decoder.channels == 0 || decoder.channels > 2 {
            bail!(
                "only mono/stereo is supported for now (got {} channels)",
                decoder.channels
            )
        }

        // Step 2: Get the metadata.
        let metadata = Metadata::read(input)?;
        let mut comments = Comments::create();

        for (key, value) in to_r128_gains(&metadata.comments) {
            comments
                .add_string(format!("{key}={value}"))
                .with_context(|| format!("failed to add tag {key}"))?;
        }
        if let Some(cover) = &metadata.cover {
            comments
                .add_picture_from_memory(
                    cover.data(),
                    opusenc::PictureType::FrontCover,
                    None::<&[u8]>,
                )
                .context("failed to add cover")?;
        }

        // Step 3: Create the encoder.
        // Luckily, opusenc resamples to 48kHz automatically.
        let mut encoder = Encoder::create_file(
            output,
            comments,
            decoder.rate as i32,
            decoder.channels,
            MappingFamily::MonoStereo,
        )
        .context("failed to create OPUS encoder")?;

        // Step 4: Settings
        let kbps = self
            .bitrate_kbps
            .unwrap_or_else(|| default_bitrate_kbps(decoder.channels));
        encoder
            .set_bitrate(kbps as i32 * 1000)
            .context("failed to set bitrate")?;
        encoder
            .set_vbr_enabled(true)
            .context("failed to enable VBR")?;
        encoder
            .set_vbr_constraint(false)
            .context("failed to set unconstrained VBR")?;
        encoder
            .set_complexity(10)
            .context("failed to set complexity")?;
        match decoder.bits {
            Some(bits) => encoder
                .set_lsb_depth(bits.clamp(8, 24) as i32)
                .context("failed to set LSB depth")?,
            None => debug!(
                "{}: unknown source bit depth, leaving LSB depth at its default",
                input.display()
            ),
        }

        // Step 5: Read stream and encode
        while let Some(block) = decoder.next_block()? {
            encoder.write_float(block).context("failed to encode")?;
        }
        encoder.drain().context("failed to finish the OPUS file")?;

        Ok(())
    }
}

/// Rewrite the loudness tags following the RFC 7845.
/// ReplayGain gains become R128 gains, existing R128 gains are kept.
/// The ReplayGain tags will be dropped.
fn to_r128_gains(comments: &[(String, String)]) -> Vec<(String, String)> {
    let mut results: Vec<(String, String)> = comments
        .iter()
        .filter(|(key, _)| !key.starts_with("REPLAYGAIN_") && !key.starts_with("R128_"))
        .cloned()
        .collect();

    for (replaygain_key, r128_key) in GAINS {
        let converted = comments
            .iter()
            .find(|(k, _)| k == replaygain_key)
            .and_then(|(_, v)| replaygain_to_r128(v));
        let existing = comments
            .iter()
            .find(|(k, _)| k == r128_key)
            .map(|(_, v)| v.to_string());

        if let Some(value) = converted.or(existing) {
            results.push((r128_key.to_string(), value));
        }
    }

    results
}

fn replaygain_to_r128(value: &str) -> Option<String> {
    let db: f64 = value.trim().trim_end_matches("dB").trim().parse().ok()?;
    if !db.is_finite() {
        return None;
    }

    let q78 = ((db + R128_OFFSET_DB) * 256.0)
        .round()
        .clamp(i16::MIN.into(), i16::MAX.into());

    Some((q78 as i16).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build owned comments from string literals.
    fn comments(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn correctly_converts_replaygain_to_r128() {
        assert_eq!(replaygain_to_r128("-11.19 dB").as_deref(), Some("-4145"));
        assert_eq!(replaygain_to_r128("+2.50 dB").as_deref(), Some("-640"));
    }

    #[test]
    fn keeps_existing_r128_when_no_replaygain() {
        let input = comments(&[("TITLE", "Shelter"), ("R128_TRACK_GAIN", "-3776")]);

        assert_eq!(to_r128_gains(&input), input);
    }

    #[test]
    fn converting_replaygain_wins_over_keeping_existing_r128() {
        let input = comments(&[
            ("R128_TRACK_GAIN", "-3776"),
            ("REPLAYGAIN_TRACK_GAIN", "-11.19 dB"),
        ]);

        assert_eq!(
            to_r128_gains(&input),
            comments(&[("R128_TRACK_GAIN", "-4145")])
        );
    }

    #[test]
    fn drops_replaygain_peaks_while_keeping_other_tags_in_order() {
        let input = comments(&[
            ("TITLE", "Shelter"),
            ("REPLAYGAIN_TRACK_GAIN", "-11.19 dB"),
            ("REPLAYGAIN_TRACK_PEAK", "1.000000"),
            ("ARTIST", "Porter Robinson & Madeon"),
        ]);

        assert_eq!(
            to_r128_gains(&input),
            comments(&[
                ("TITLE", "Shelter"),
                ("ARTIST", "Porter Robinson & Madeon"),
                ("R128_TRACK_GAIN", "-4145"),
            ])
        );
    }

    #[test]
    fn ignores_unreadable_replaygain() {
        let input = comments(&[("TITLE", "Shelter"), ("REPLAYGAIN_TRACK_GAIN", "loud")]);

        assert_eq!(to_r128_gains(&input), comments(&[("TITLE", "Shelter")]));
    }
}
