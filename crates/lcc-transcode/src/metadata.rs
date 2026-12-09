use std::{
    io::{Read, Seek},
    path::Path,
};

use anyhow::{Context, Result, bail};
use lofty::{
    config::ParseOptions,
    file::AudioFile,
    flac::FlacFile,
    ogg::OggPictureStorage,
    picture::{Picture, PictureType},
    probe::Probe,
};

/// Vorbis comment keys that will be carried over (whitelisted). Everything else is dropped
const KEEP: &[&str] = &[
    // Main
    "TITLE",
    "ARTIST",
    "ARTISTS",
    "ARTISTSORT",
    "ARTISTSSORT",
    "ALBUM",
    "ALBUMARTIST",
    "ALBUMARTISTS",
    "ALBUMARTISTSORT",
    "ALBUMARTISTSSORT",
    "TRACKNUMBER",
    "TRACKTOTAL",
    "DISCNUMBER",
    "DISCTOTAL",
    "DATE",
    "ORIGINALDATE",
    "GENRE",
    "COMMENT",
    "CATALOGNUMBER",
    "RELEASETYPE",
    "MUSICBRAINZ_TRACKID",
    "MUSICBRAINZ_RELEASETRACKID",
    "MUSICBRAINZ_ALBUMID",
    "MUSICBRAINZ_ARTISTID",
    "MUSICBRAINZ_ALBUMARTISTID",
    "MUSICBRAINZ_RELEASEGROUPID",
    // Loudness
    "REPLAYGAIN_TRACK_GAIN",
    "REPLAYGAIN_TRACK_PEAK",
    "REPLAYGAIN_ALBUM_GAIN",
    "REPLAYGAIN_ALBUM_PEAK",
    // Navidrome
    "ISRC",
    "MEDIA",
];

/// Alternative comment keys that means the same thing.
/// - Left side indicate alias.
/// - Right side indicate the recommended keys.
const ALIASES: &[(&str, &str)] = &[
    ("TOTALTRACKS", "TRACKTOTAL"),
    ("TOTALDISCS", "DISCTOTAL"),
    ("ORIGINALYEAR", "ORIGINALDATE"),
];

/// Returns the front cover from the list of pictures. Returns the first entry if not exist
fn pick_cover(pictures: &[&Picture]) -> Option<Picture> {
    pictures
        .iter()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())
        .map(|p| (*p).clone())
}

/// Rename each alternative comment key into the preferred key, but only if the preferred key is missing.
/// If both exist, then nothing is done.
fn resolve_aliases(comments: &mut [(String, String)]) {
    for (alias, preferred) in ALIASES {
        if comments.iter().any(|(key, _)| key == preferred) {
            continue;
        }
        for (key, _) in comments.iter_mut() {
            if key == alias {
                *key = preferred.to_string();
            }
        }
    }
}

/// Clean all vorbis comment keys
/// Uppercase the keys, remove unused aliases, and filter the keys
fn clean_comments<'a>(items: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<(String, String)> {
    let mut comments: Vec<(String, String)> = items
        .map(|(key, value)| (key.to_ascii_uppercase(), value.to_string()))
        .collect();

    resolve_aliases(&mut comments);

    comments
        .into_iter()
        .filter(|(key, _)| KEEP.contains(&key.as_str()))
        .collect()
}

/// Decoded metadata of an audio
#[derive(Debug)]
pub struct Metadata {
    /// List of metadata comments on an audio
    pub comments: Vec<(String, String)>,
    /// The cover that is used on the audio
    pub cover: Option<Picture>,
}

impl Metadata {
    pub fn read(path: &Path) -> Result<Self> {
        Self::read_any(path).context("failed to read tags")
    }

    fn read_any(path: &Path) -> Result<Self> {
        let probed_file = Probe::open(path)?.guess_file_type()?;

        match probed_file.file_type() {
            Some(lofty::file::FileType::Flac) => Self::read_flac(probed_file.into_inner()),
            other => bail!("unsupported format for tags ({other:?})"),
        }
    }

    fn read_flac(mut reader: impl Read + Seek) -> Result<Self> {
        let flac = FlacFile::read_from(&mut reader, ParseOptions::default())
            .context("invalid FLAC file")?;

        let comments: Vec<(String, String)> = match flac.vorbis_comments() {
            Some(vc) => clean_comments(vc.items()),
            None => Vec::new(),
        };
        let pictures: Vec<&Picture> = flac.pictures().iter().map(|(p, _)| p).collect();

        Ok(Self {
            comments,
            cover: pick_cover(&pictures),
        })
    }
}
