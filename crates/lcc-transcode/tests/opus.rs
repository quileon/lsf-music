#![cfg(feature = "opus")]
mod common;

use std::fs::File;

use lcc_transcode::{Transcoder, metadata::Metadata, opus::Opus};
use lofty::{
    config::ParseOptions,
    file::AudioFile,
    ogg::{OggPictureStorage, OpusFile},
    picture::PictureType,
};
use tempfile::TempDir;

use crate::common::fixture;

/// Transcode a fixture into a temporary directory and sends the result back.
fn transcode(name: &str) -> OpusFile {
    let output_dir = TempDir::new().unwrap();
    let output_path = output_dir.path().join("out.opus");

    Opus::default()
        .transcode(&fixture(name), &output_path)
        .unwrap();

    let mut file = File::open(output_path).unwrap();
    OpusFile::read_from(&mut file, ParseOptions::default()).unwrap()
}

#[test]
fn output_is_valid_opus() {
    let opus = transcode("tagged.flac");
    let props = opus.properties();

    assert_eq!(props.channels(), 2);
    assert_eq!(props.input_sample_rate(), 44_100);

    let seconds = props.duration().as_secs_f64();
    assert!((seconds - 1.0).abs() < 0.005, "duration was {seconds} s")
}

#[test]
fn carries_over_the_kept_tags() {
    let opus = transcode("tagged.flac");
    let expected_metadata = Metadata::read(&fixture("tagged.flac")).unwrap().comments;

    let actual: Vec<(String, String)> = opus
        .vorbis_comments()
        .items()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();

    assert_eq!(actual, expected_metadata);
}

#[test]
fn carries_over_the_cover() {
    let opus = transcode("tagged.flac");
    let expected_cover = Metadata::read(&fixture("tagged.flac"))
        .unwrap()
        .cover
        .unwrap();

    let pictures = opus.vorbis_comments().pictures();
    assert_eq!(pictures.len(), 1);

    let (cover, _) = &pictures[0];
    assert_eq!(cover.pic_type(), PictureType::CoverFront);
    assert_eq!(cover.data(), expected_cover.data());
}

#[test]
fn file_without_tags_gives_empty_metadata() {
    let opus = transcode("plain.flac");

    assert_eq!(opus.vorbis_comments().items().len(), 0);
    assert!(opus.vorbis_comments().pictures().is_empty());
}

#[test]
fn transcodes_alac_with_its_tags_and_cover() {
    let opus = transcode("alac.m4a");
    let expected_metadata = Metadata::read(&fixture("alac.m4a")).unwrap().comments;

    let actual: Vec<(String, String)> = opus
        .vorbis_comments()
        .items()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();

    assert_eq!(opus.properties().channels(), 2);
    assert_eq!(actual, expected_metadata);
    assert_eq!(opus.vorbis_comments().pictures().len(), 1);
}
