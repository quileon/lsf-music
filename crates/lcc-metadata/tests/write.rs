mod common;

use lcc_metadata::{Picture, PictureKind, Tags};

use crate::common::{fixture, fixture_copy, values};

/// Build owned comments from string literals.
fn comments(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[test]
fn writing_what_was_read_changes_nothing() {
    for name in ["tagged.flac", "covers.flac", "plain.flac"] {
        let (_dir, path) = fixture_copy(name);
        let before = Tags::read(&path).unwrap();

        before.write(&path).unwrap();

        assert_eq!(Tags::read(&path).unwrap(), before, "{name}");
    }
}

#[test]
fn writes_new_tags() {
    let (_dir, path) = fixture_copy("plain.flac");
    let tags = Tags {
        comments: comments(&[
            ("TITLE", "Lemon"),
            ("ARTIST", "米津玄師"),
            ("ARTISTS", "Porter Robinson"),
            ("ARTISTS", "Madeon"),
            ("DISCSUBTITLE", "Live"),
        ]),
        pictures: Vec::new(),
    };

    tags.write(&path).unwrap();

    let written = Tags::read(&path).unwrap();
    assert_eq!(values(&written, "TITLE"), ["Lemon"]);
    assert_eq!(values(&written, "ARTIST"), ["米津玄師"]);
    assert_eq!(values(&written, "ARTISTS"), ["Porter Robinson", "Madeon"]);
    assert_eq!(values(&written, "DISCSUBTITLE"), ["Live"]);
}

#[test]
fn replaces_all_pictures() {
    let (_dir, path) = fixture_copy("covers.flac");
    let mut tags = Tags::read(&path).unwrap();
    let front = tags.pictures[1].clone();
    tags.pictures = vec![front.clone()];

    tags.write(&path).unwrap();

    assert_eq!(Tags::read(&path).unwrap().pictures, [front]);
}

#[test]
fn keeps_other_picture_kinds() {
    let (_dir, path) = fixture_copy("plain.flac");
    let front = Tags::read(&fixture("tagged.flac")).unwrap().pictures[0].clone();
    let booklet = Picture {
        kind: PictureKind::Other(5),
        ..front
    };
    let tags = Tags {
        comments: Vec::new(),
        pictures: vec![booklet.clone()],
    };

    tags.write(&path).unwrap();

    assert_eq!(Tags::read(&path).unwrap().pictures, [booklet]);
}

#[test]
fn skips_empty_values() {
    let (_dir, path) = fixture_copy("plain.flac");
    let tags = Tags {
        comments: comments(&[("TITLE", "Lemon"), ("DATE", "")]),
        pictures: Vec::new(),
    };

    tags.write(&path).unwrap();

    assert_eq!(
        Tags::read(&path).unwrap().comments,
        comments(&[("TITLE", "Lemon")])
    );
}

#[test]
fn rejects_invalid_keys() {
    let (_dir, path) = fixture_copy("plain.flac");
    let tags = Tags {
        comments: comments(&[("TI=TLE", "x")]),
        pictures: Vec::new(),
    };

    let err = tags.write(&path).unwrap_err();
    assert!(format!("{err:#}").contains("invalid tag key"), "{err:#}");
}

#[test]
fn refuses_to_write_mp4() {
    let (_dir, path) = fixture_copy("alac.m4a");
    let before = Tags::read(&path).unwrap();
    let tags = Tags {
        comments: comments(&[("TITLE", "Lemon")]),
        pictures: Vec::new(),
    };

    let err = tags.write(&path).unwrap_err();
    assert!(format!("{err:#}").contains("unsupported format"), "{err:#}");
    // The file is untouched
    assert_eq!(Tags::read(&path).unwrap(), before);
}
