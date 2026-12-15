mod common;

use lcc_transcode::decoder::Decoder;

use crate::common::fixture;

/// Decode the whole file and count its samples (all channels together).
fn count_samples(decoder: &mut Decoder) -> usize {
    let mut total = 0;
    while let Some(block) = decoder.next_block().unwrap() {
        total = total + block.len();
    }
    total
}

#[test]
fn decodes_flac() {
    let mut decoder = Decoder::open(&fixture("plain.flac")).unwrap();

    assert_eq!(decoder.rate, 44_100);
    assert_eq!(decoder.channels, 2);
    assert_eq!(count_samples(&mut decoder), 44_100 * 2);
}

#[test]
fn decodes_alac() {
    let mut decoder = Decoder::open(&fixture("plain.m4a")).unwrap();

    assert_eq!(decoder.rate, 44_100);
    assert_eq!(decoder.channels, 2);
    assert_eq!(count_samples(&mut decoder), 44_100 * 2);
}

#[test]
fn refuses_lossy_codecs() {
    let err = Decoder::open(&fixture("aac.m4a")).unwrap_err();

    assert!(err.to_string().contains("not supported"), "{err:#}");
}

#[test]
fn ends_with_none_and_stays_ended() {
    let mut decoder = Decoder::open(&fixture("plain.flac")).unwrap();
    count_samples(&mut decoder);

    assert!(decoder.next_block().unwrap().is_none());
}
