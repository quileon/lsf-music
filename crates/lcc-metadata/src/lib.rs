//! Read the tags and pictures of audio files, with Vorbis comment names for every format.

use std::{
    io::{Read, Seek},
    path::Path,
};

use anyhow::{Context, Result, bail};
use lofty::{
    config::ParseOptions,
    file::{AudioFile, FileType},
    flac::FlacFile,
    mp4::Mp4File,
    ogg::{OggPictureStorage, tag::VorbisComments},
    picture::{
        MimeType as LoftyMimeType, Picture as LoftyPicture, PictureType as LoftyPictureType,
    },
    probe::Probe,
    tag::Tag as LoftyTag,
};

/// Picture type that tells what a picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureKind {
    Front,
    Back,
    Other,
}

impl PictureKind {
    fn from_lofty_picture_type(lofty_picture_type: LoftyPictureType) -> Self {
        match lofty_picture_type {
            LoftyPictureType::CoverFront => Self::Front,
            LoftyPictureType::CoverBack => Self::Back,
            _ => Self::Other,
        }
    }
}

/// The format of picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PictureFormat {
    Jpeg,
    Png,
    Other(String),
}

impl PictureFormat {
    fn from_lofty_mime_type(lofty_mime_type: &LoftyMimeType) -> Self {
        match lofty_mime_type {
            LoftyMimeType::Png => Self::Png,
            LoftyMimeType::Jpeg => Self::Jpeg,
            other => Self::Other(other.as_str().to_string()),
        }
    }
}

/// An embedded picture resides inside tags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub kind: PictureKind,
    pub format: Option<PictureFormat>,
    pub description: Option<String>,
    pub data: Vec<u8>,
}

impl Picture {
    fn from_lofty_picture(lofty_picture: &LoftyPicture) -> Self {
        Self {
            kind: PictureKind::from_lofty_picture_type(lofty_picture.pic_type()),
            format: lofty_picture
                .mime_type()
                .map(PictureFormat::from_lofty_mime_type),
            description: lofty_picture.description().map(|desc| desc.to_string()),
            data: lofty_picture.data().to_vec(),
        }
    }
}

/// The tags of an audio file, as stored, with Vorbis comment names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tags {
    /// Key/value pairs in file order. Keys are as stored (not uppercase) and can be repeated.
    pub comments: Vec<(String, String)>,
    /// Every embedded picture, in file order.
    pub pictures: Vec<Picture>,
}

impl Tags {
    /// Read the tags inside a music file pointed by `path`.
    pub fn read(path: &Path) -> Result<Self> {
        Self::read_any(path).with_context(|| format!("{}: failed to read its tags", path.display()))
    }

    fn read_any(path: &Path) -> Result<Self> {
        let probed_file = Probe::open(path)?.guess_file_type()?;

        match probed_file.file_type() {
            Some(FileType::Flac) => Self::read_flac(probed_file.into_inner()),
            Some(FileType::Mp4) => Self::read_mp4(probed_file.into_inner()),
            Some(other) => bail!("unsupported music format to read its tags ({other:?})"),
            None => bail!("music format can't be read"),
        }
    }

    fn read_flac(mut reader: impl Read + Seek) -> Result<Self> {
        let flac = FlacFile::read_from(&mut reader, ParseOptions::default())
            .context("invalid FLAC file")?;

        let comments: Vec<(String, String)> = match flac.vorbis_comments() {
            Some(vc) => owned_items(vc.items()),
            None => Vec::new(),
        };
        let pictures: Vec<Picture> = flac
            .pictures()
            .iter()
            .map(|(p, _)| Picture::from_lofty_picture(p))
            .collect();

        Ok(Self { comments, pictures })
    }

    fn read_mp4(mut reader: impl Read + Seek) -> Result<Self> {
        let mp4 =
            Mp4File::read_from(&mut reader, ParseOptions::default()).context("invalid MP4 file")?;

        let vorbis_comments = match mp4.ilst() {
            Some(ilst) => LoftyTag::from(ilst.clone()).into(),
            None => VorbisComments::new(),
        };

        let comments: Vec<(String, String)> = owned_items(vorbis_comments.items());
        let pictures: Vec<Picture> = vorbis_comments
            .pictures()
            .iter()
            .map(|(p, _)| Picture::from_lofty_picture(p))
            .collect();

        Ok(Self { comments, pictures })
    }
}

fn owned_items<'a>(items: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<(String, String)> {
    items
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}
