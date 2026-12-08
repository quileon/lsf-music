use std::{
    fs,
    path::{Path, PathBuf},
};

use lcc_transcode::metadata::Metadata;
use lofty::picture::PictureType;
use tempfile::TempDir;

/// Path to a file in tests/fixtures
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Get every value in metadata comment associated with a key, in order
fn values<'a>(metadata: &'a Metadata, key: &str) -> Vec<&'a str> {
    metadata
        .comments
        .iter()
        .filter(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .collect()
}

/// Creates a file and its missing parent directory
fn touch(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

#[test]
fn keeps_whitelisted_tags() {
    let metadata = Metadata::read(&fixture("tagged.flac")).unwrap();

    assert_eq!(values(&metadata, "TITLE"), ["Shelter"]);
    assert_eq!(values(&metadata, "ALBUM"), ["Shelter"]);
    assert_eq!(values(&metadata, "ORIGINALDATE"), ["2016-08-11"]);
    assert_eq!(values(&metadata, "REPLAYGAIN_TRACK_GAIN"), ["-11.19 dB"]);
}

#[test]
fn keeps_multivalue_keys() {
    let metadata = Metadata::read(&fixture("tagged.flac")).unwrap();

    assert_eq!(values(&metadata, "ARTIST"), ["Porter Robinson & Madeon"]);
    assert_eq!(values(&metadata, "ARTISTS"), ["Porter Robinson", "Madeon"]);
    assert_eq!(
        values(&metadata, "ALBUMARTIST"),
        ["Porter Robinson & Madeon"]
    );
    assert_eq!(
        values(&metadata, "ALBUMARTISTS"),
        ["Porter Robinson", "Madeon"]
    );
    assert_eq!(
        values(&metadata, "ARTISTSORT"),
        ["Robinson, Porter & Madeon"]
    );
    assert_eq!(
        values(&metadata, "ARTISTSSORT"),
        ["Robinson, Porter", "Madeon"]
    );
    assert_eq!(
        values(&metadata, "MUSICBRAINZ_ARTISTID"),
        [
            "4ae36ade-1798-48c4-b06b-cc68b7d3d83f",
            "fa1de503-aba7-41fa-a1ed-371b3e87a717",
        ]
    );
    assert_eq!(
        values(&metadata, "MUSICBRAINZ_ALBUMARTISTID"),
        [
            "4ae36ade-1798-48c4-b06b-cc68b7d3d83f",
            "fa1de503-aba7-41fa-a1ed-371b3e87a717",
        ]
    );
}

#[test]
fn drops_tags_not_in_whitelist() {
    let metadata = Metadata::read(&fixture("tagged.flac")).unwrap();

    for key in [
        "COPYRIGHT",
        "SCRIPT",
        "LABEL",
        "RELEASESTATUS",
        "RELEASECOUNTRY",
        "REPLAYGAIN_REFERENCE_LOUDNESS",
    ] {
        assert!(values(&metadata, key).is_empty(), "{key} should be dropped");
    }
}

#[test]
fn keeps_one_spelling_of_duplicates() {
    let metadata = Metadata::read(&fixture("tagged.flac")).unwrap();

    assert_eq!(values(&metadata, "TRACKTOTAL"), ["1"]);
    assert_eq!(values(&metadata, "DISCTOTAL"), ["1"]);
    assert!(values(&metadata, "TOTALTRACKS").is_empty());
    assert!(values(&metadata, "TOTALDISCS").is_empty());
    assert!(values(&metadata, "ORIGINALYEAR").is_empty());
}

#[test]
fn uppercases_keys() {
    let metadata = Metadata::read(&fixture("tagged.flac")).unwrap();

    assert_eq!(values(&metadata, "COMMENT"), ["lowercase key"]);
}

#[test]
fn reads_front_cover() {
    let metadata = Metadata::read(&fixture("tagged.flac")).unwrap();

    let cover = metadata.cover.expect("tagged.flac has a cover picture");
    assert_eq!(cover.pic_type(), PictureType::CoverFront);
}

#[test]
fn prefers_front_cover_over_earlier_pictures() {
    let metadata = Metadata::read(&fixture("covers.flac")).unwrap();

    let cover = metadata.cover.expect("covers.flac has pictures");
    assert_eq!(cover.pic_type(), PictureType::CoverFront);
}

#[test]
fn falls_back_to_any_picture() {
    let metadata = Metadata::read(&fixture("back-only.flac")).unwrap();

    let cover = metadata.cover.expect("back-only.flac has a picture");
    assert_eq!(cover.pic_type(), PictureType::CoverBack);
}

#[test]
fn file_without_tags_is_empty() {
    let metadata = Metadata::read(&fixture("plain.flac")).unwrap();

    assert!(metadata.comments.is_empty());
    assert!(metadata.cover.is_none());
}

#[test]
fn rejects_unknown_format() {
    let input = TempDir::new().unwrap();
    let path = input.path().join("notes.txt");
    touch(&path, "not audio");

    let err = Metadata::read(&path).unwrap_err();
    assert!(
        format!("{err:#}").contains("unsupported format"),
        "got: {err:#}"
    )
}

#[test]
fn rejects_fake_flac() {
    let input = TempDir::new().unwrap();
    let path = input.path().join("fake.flac");
    touch(&path, "not audio");

    let err = Metadata::read(&path).unwrap_err();
    assert!(
        format!("{err:#}").contains("invalid FLAC file"),
        "got: {err:#}"
    )
}
