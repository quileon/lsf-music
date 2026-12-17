mod common;

use std::fs;

use lcc_metadata::{PictureFormat, PictureKind, Tags};
use tempfile::TempDir;

use crate::common::{fixture, values};

#[test]
fn reads_flac_tags_as_stored() {
    let tags = Tags::read(&fixture("tagged.flac")).unwrap();

    assert_eq!(values(&tags, "TITLE"), ["Shelter"]);
    // Not uppercased
    assert_eq!(values(&tags, "comment"), ["lowercase key"]);
    // Not filtered
    assert!(!values(&tags, "REPLAYGAIN_TRACK_PEAK").is_empty());
}

#[test]
fn reads_every_picture_in_order() {
    let tags = Tags::read(&fixture("covers.flac")).unwrap();
    let kinds: Vec<PictureKind> = tags.pictures.iter().map(|p| p.kind).collect();

    assert_eq!(kinds, [PictureKind::Back, PictureKind::Front]);
    assert_eq!(tags.pictures[1].format, Some(PictureFormat::Jpeg));
}

#[test]
fn reads_mp4_tags_with_vorbis_names() {
    let tags = Tags::read(&fixture("alac.m4a")).unwrap();

    assert_eq!(values(&tags, "TITLE"), ["Shelter"]);
    assert_eq!(values(&tags, "ALBUMARTIST"), ["Porter Robinson & Madeon"]);
    assert_eq!(values(&tags, "TRACKNUMBER"), ["1"]);
    assert_eq!(values(&tags, "TRACKTOTAL"), ["12"]);
    assert_eq!(tags.pictures.len(), 1);
    assert_eq!(tags.pictures[0].format, Some(PictureFormat::Jpeg));
}

#[test]
fn files_without_tags_are_empty() {
    for name in ["plain.flac", "plain.m4a"] {
        let tags = Tags::read(&fixture(name)).unwrap();

        assert!(tags.comments.is_empty(), "{name}");
        assert!(tags.pictures.is_empty(), "{name}");
    }
}

#[test]
fn rejects_unknown_format() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("notes.txt");

    fs::write(&path, "not audio").unwrap();

    let err = Tags::read(&path).unwrap_err();
    assert!(
        format!("{err:#}").contains("music format can't be read"),
        "{err:#}"
    );
}
