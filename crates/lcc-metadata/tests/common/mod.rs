#![allow(dead_code)]

use std::path::{Path, PathBuf};

use lcc_metadata::Tags;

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
