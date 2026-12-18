//! Embedded pictures (covers) and their conversion to and from lofty.

use lofty::picture::{
    MimeType as LoftyMimeType, Picture as LoftyPicture, PictureType as LoftyPictureType,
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
    pub(crate) fn from_lofty_picture(lofty_picture: &LoftyPicture) -> Self {
        Self {
            kind: PictureKind::from_lofty_picture_type(lofty_picture.pic_type()),
            format: lofty_picture
                .mime_type()
                .map(PictureFormat::from_lofty_mime_type),
            description: lofty_picture.description().map(|desc| desc.to_string()),
            data: lofty_picture.data().to_vec(),
        }
    }

    pub(crate) fn to_lofty_picture(&self) -> LoftyPicture {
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
