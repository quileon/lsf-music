#![allow(dead_code)]

use std::{
    fs,
    path::{Path, PathBuf},
};

use lcc_metadata::Tags;
use tempfile::TempDir;

/// Path to a file inside fixtures directory.
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

/// Get every value of a key, in order.
pub fn values<'a>(tags: &'a Tags, key: &str) -> Vec<&'a str> {
    tags.comments
        .iter()
        .filter(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .collect()
}

/// Copy a fixture into a fresh temp dir, so a test can modify it.
/// Returns the `TempDir` and the path to copied fixture file.
pub fn fixture_copy(name: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(name);
    fs::copy(fixture(name), &path).unwrap();
    (dir, path)
}
