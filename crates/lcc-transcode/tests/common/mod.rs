#![allow(dead_code)]

use std::{
    fs,
    path::{Path, PathBuf},
};

use lcc_transcode::metadata::Metadata;

/// Creates a file and its missing parent directory
pub fn touch(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

/// Path to a file inside fixtures directory.
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

/// Get every value in metadata comment associated with a key, in order
pub fn values<'a>(metadata: &'a Metadata, key: &str) -> Vec<&'a str> {
    metadata
        .comments
        .iter()
        .filter(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .collect()
}
