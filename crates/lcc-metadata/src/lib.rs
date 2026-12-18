//! Read and write tags and pictures of audio files, with Vorbis comment names for every format.

mod model;
mod picture;
mod tags;

pub use picture::{Picture, PictureFormat, PictureKind};
pub use tags::Tags;
