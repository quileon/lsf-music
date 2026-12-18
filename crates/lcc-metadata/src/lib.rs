//! Read and write tags and pictures of audio files, with Vorbis comment names for every format.

use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek},
    path::Path,
};

use anyhow::{Context, Result, bail};
use lofty::{
    config::{ParseOptions, WriteOptions},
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
    Other(u8),
}

impl PictureKind {
    fn from_lofty_picture_type(lofty_picture_type: LoftyPictureType) -> Self {
        match lofty_picture_type {
            LoftyPictureType::CoverFront => Self::Front,
            LoftyPictureType::CoverBack => Self::Back,
            other => Self::Other(other.as_u8()),
        }
    }

    fn to_lofty_picture_type(self) -> LoftyPictureType {
        match self {
            Self::Front => LoftyPictureType::CoverFront,
            Self::Back => LoftyPictureType::CoverBack,
            Self::Other(id) => LoftyPictureType::from_u8(id),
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

    fn to_lofty_mime_type(&self) -> LoftyMimeType {
        match self {
            Self::Jpeg => LoftyMimeType::Jpeg,
            Self::Png => LoftyMimeType::Png,
            Self::Other(mime) => LoftyMimeType::from_str(mime),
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

    fn to_lofty_picture(&self) -> LoftyPicture {
        let mut builder =
            LoftyPicture::unchecked(self.data.clone()).pic_type(self.kind.to_lofty_picture_type());
        if let Some(format) = &self.format {
            builder = builder.mime_type(format.to_lofty_mime_type());
        }
        if let Some(description) = &self.description {
            builder = builder.description(description.clone());
        }
        builder.build()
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

    /// Replace all tags and pictures of a FLAC file with these.
    /// Comments with an empty value are not written.
    pub fn write(&self, path: &Path) -> Result<()> {
        self.write_any(path)
            .with_context(|| format!("{}: failed to write tags", path.display()))
    }

    fn read_any(path: &Path) -> Result<Self> {
        let probed_file = Probe::open(path)?.guess_file_type()?;

        match probed_file.file_type() {
            Some(FileType::Flac) => Self::read_flac(probed_file.into_inner()),
            Some(FileType::Mp4) => Self::read_mp4(probed_file.into_inner()),
            Some(other) => bail!("unsupported format ({other:?})"),
            None => bail!("unknown format"),
        }
    }

    fn write_any(&self, path: &Path) -> Result<()> {
        if let Some((key, _)) = self.comments.iter().find(|(key, _)| !is_valid_key(key)) {
            bail!("invalid tag key {key:?}");
        }

        let file_type = Probe::open(path)?.guess_file_type()?.file_type();
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;

        match file_type {
            Some(FileType::Flac) => self.write_flac(&mut file),
            Some(other) => {
                bail!("unsupported format, only FLAC currently possible (got {other:?})")
            }
            None => bail!("unknown format"),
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

    fn write_flac(&self, file: &mut File) -> Result<()> {
        let mut flac =
            FlacFile::read_from(file, ParseOptions::default()).context("invalid FLAC file")?;

        flac.set_vorbis_comments(self.to_vorbis_comments());
        flac.remove_pictures();
        for picture in &self.pictures {
            flac.insert_picture(picture.to_lofty_picture(), None)?;
        }

        file.rewind()?;
        flac.save_to(file, WriteOptions::default())?;
        Ok(())
    }

    fn to_vorbis_comments(&self) -> VorbisComments {
        let mut vorbis_comments = VorbisComments::new();
        for (key, value) in &self.comments {
            if !value.is_empty() {
                vorbis_comments.push(key.clone(), value.clone());
            }
        }
        vorbis_comments
    }
}

fn owned_items<'a>(items: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<(String, String)> {
    items
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

fn is_valid_key(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| (0x20..=0x7D).contains(&b) && b != b'=')
}
