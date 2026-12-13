mod common;

use lcc_transcode::decoder::Pcm;

use crate::common::fixture;

#[test]
fn decodes_flac() {
    let pcm = Pcm::decode(&fixture("plain.flac")).unwrap();

    assert_eq!(pcm.rate, 44_100);
    assert_eq!(pcm.channels, 2);
    assert_eq!(pcm.samples.len(), 44_100 * 2);
}

#[test]
fn decodes_alac() {
    let pcm = Pcm::decode(&fixture("plain.m4a")).unwrap();

    assert_eq!(pcm.rate, 44_100);
    assert_eq!(pcm.channels, 2);
    assert_eq!(pcm.samples.len(), 44_100 * 2);
}

#[test]
fn refuses_lossy_codecs() {
    let err = Pcm::decode(&fixture("aac.m4a")).unwrap_err();

    assert!(err.to_string().contains("not supported"), "{err:#}");
}
