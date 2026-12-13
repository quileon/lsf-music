mod common;

use std::{fs, path::Path};

use anyhow::{Result, bail};
use lcc_transcode::{Transcoder, batch};
use tempfile::TempDir;

use crate::common::touch;

/// A fake transcoder that copies input's bytes to the output.
/// Files whose name contains "bad" will write half an output then fails.
struct FakeTranscoder;

impl Transcoder for FakeTranscoder {
    fn extension(&self) -> &str {
        "out"
    }

    fn transcode(&self, input: &Path, output: &Path) -> Result<()> {
        if input.to_string_lossy().contains("bad") {
            fs::write(output, "half")?;
            bail!("fake failure");
        }
        fs::copy(input, output)?;
        Ok(())
    }
}

#[test]
fn keeps_folder_structure() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("Artist/Album/01.flac"), "one");
    touch(&input.path().join("Artist/Album/CD2/01.flac"), "two");

    batch(&FakeTranscoder, input.path(), output.path()).unwrap();

    assert_eq!(
        fs::read_to_string(output.path().join("Artist/Album/01.out")).unwrap(),
        "one"
    );
    assert_eq!(
        fs::read_to_string(output.path().join("Artist/Album/CD2/01.out")).unwrap(),
        "two"
    );
}

#[test]
fn only_transcode_supported_extensions() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("01.flac"), "audio");
    touch(&input.path().join("02.m4a"), "audio");
    touch(&input.path().join("notes.txt"), "text");
    touch(&input.path().join("rip.log"), "log");

    batch(&FakeTranscoder, input.path(), output.path()).unwrap();

    assert!(output.path().join("01.out").exists());
    assert!(output.path().join("02.out").exists());
    assert!(!output.path().join("notes.out").exists());
    assert!(!output.path().join("notes.txt").exists());
    assert!(!output.path().join("rip.out").exists());
    assert!(!output.path().join("rip.log").exists());
}

#[test]
fn copies_supported_sidecar_files_as_they_are() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("Album/01.flac"), "audio");
    touch(&input.path().join("Album/01.lrc"), "lyrics");
    touch(&input.path().join("Album/cover.jpg"), "image");

    batch(&FakeTranscoder, input.path(), output.path()).unwrap();

    assert_eq!(
        fs::read_to_string(output.path().join("Album/01.lrc")).unwrap(),
        "lyrics"
    );
    assert_eq!(
        fs::read_to_string(output.path().join("Album/cover.jpg")).unwrap(),
        "image"
    );
    assert!(!output.path().join("Album/01.lrc.part").exists());
}

#[test]
fn skips_existing_copies() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("01.lrc"), "new");
    touch(&output.path().join("01.lrc"), "old");

    batch(&FakeTranscoder, input.path(), output.path()).unwrap();

    assert_eq!(
        fs::read_to_string(output.path().join("01.lrc")).unwrap(),
        "old"
    );
}

#[test]
fn skips_existing_transcoded_outputs() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("01.flac"), "new");
    touch(&output.path().join("01.out"), "old");

    batch(&FakeTranscoder, input.path(), output.path()).unwrap();

    assert_eq!(
        fs::read_to_string(output.path().join("01.out")).unwrap(),
        "old"
    );
}

#[test]
fn failure_does_not_stop_the_rest() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("01.flac"), "one");
    touch(&input.path().join("02-bad.flac"), "broken");
    touch(&input.path().join("03.flac"), "three");

    let result = batch(&FakeTranscoder, input.path(), output.path());

    let err = result.unwrap_err();
    assert_eq!(err.to_string(), "1 of 3 job(s) failed");
    assert!(output.path().join("01.out").exists());
    assert!(output.path().join("03.out").exists());
}

#[test]
fn removes_partial_output_on_failure() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("bad.flac"), "broken");

    let _ = batch(&FakeTranscoder, input.path(), output.path());

    assert!(!output.path().join("bad.out.part").exists());
    assert!(!output.path().join("bad.out").exists());
}

#[test]
fn leaves_no_part_file_on_success() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("01.flac"), "one");

    batch(&FakeTranscoder, input.path(), output.path()).unwrap();

    assert_eq!(
        fs::read_to_string(output.path().join("01.out")).unwrap(),
        "one"
    );
    assert!(!output.path().join("01.out.part").exists());
}

#[test]
fn redoes_a_file_left_unfinished_by_an_earlier_run() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    touch(&input.path().join("01.flac"), "one");
    touch(&output.path().join("01.out.part"), "half");

    batch(&FakeTranscoder, input.path(), output.path()).unwrap();

    assert_eq!(
        fs::read_to_string(output.path().join("01.out")).unwrap(),
        "one"
    );
    assert!(!output.path().join("01.out.part").exists());
}
