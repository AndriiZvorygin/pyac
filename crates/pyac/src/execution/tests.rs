//! Pack execution, driven concurrently and against golden codelets.

use crate::*;
use std::sync::{Arc, Barrier};
use std::time::Duration;

const ONE_PLUS: [u16; WORDS_PER_CODELET] = [
    0x0149, 0x881d, 0x0001, 0x245e, 0x881d, 0x0001, 0x243e, 0x8a64, 0x295e, 0, 0, 0, 0, 0, 0, 0,
];

#[test]
fn independent_cpu_sections_are_returned_in_completion_order() {
    let start = Arc::new(Barrier::new(3));
    let completed = map_independent_section(3, 3, {
        let start = Arc::clone(&start);
        move |section_index| {
            start.wait();
            let delay_ms = [40, 1, 20][section_index];
            std::thread::sleep(Duration::from_millis(delay_ms));
            section_index
        }
    });
    assert_eq!(completed, vec![1, 2, 0]);
}

#[test]
fn encodes_the_sharedPossession_unitOne_plus_unitOne_fixture() {
    let bytes = encode_pack(&[ONE_PLUS]).expect("fixture fits");

    // The header is the Pyac sentence `pyac na do hyik mwah hyif hwus li`, and it is
    // one codelet: `pyac` `na` <number quote> 1 `mwah` `hyif` `hwus` `li`.
    assert_eq!(read_u16(&bytes, 2), 0xe904, "pyac");
    assert_eq!(read_u16(&bytes, 4), 0x24de, "na");
    assert_eq!(read_u16(&bytes, 6), 0x881d, "the number quote header");
    assert_eq!(
        read_u16(&bytes, 8),
        1,
        "version one, in the quote's payload"
    );
    assert_eq!(read_u16(&bytes, 10), 0x490f, "mwah");
    assert_eq!(read_u16(&bytes, 12), 0xc818, "hyif");
    assert_eq!(read_u16(&bytes, 14), 0x8a28, "hwus");
    assert_eq!(read_u16(&bytes, 16), 0x217e, "li");

    // The payload begins at one codelet, so the GPU borrow is unchanged.
    assert_eq!(&bytes[32..34], &[0x49, 0x01]);
    assert_eq!(&bytes[46..48], &[0x64, 0x8a]);
    assert_eq!(&bytes[48..50], &[0x5e, 0x29]);
    assert_eq!(bytes.len(), 64, "one header codelet and one body codelet");
}

#[test]
fn decode_little_endian_constituentUnit_and_round_trips() {
    let bytes = encode_pack(&[ONE_PLUS, [0; WORDS_PER_CODELET]]).expect("fixtures fit");
    let decoded = decode_pack(&bytes).expect("valid pack");
    assert_eq!(decoded.codelets, vec![ONE_PLUS, [0; WORDS_PER_CODELET]]);
    assert_eq!(decoded.bytes, bytes);
    assert_eq!(encode_pack(&decoded.codelets).expect("round trip"), bytes);
}

#[test]
fn refusal_invalid_headers_with_stable_codes() {
    let bytes = encode_pack(&[ONE_PLUS]).expect("fixture fits");

    // The header is a Pyac sentence, so a wrong subject word is a wrong header.
    let mut bad_subject = bytes.clone();
    bad_subject[2] ^= 0xff;
    assert_eq!(
        decode_pack(&bad_subject).unwrap_err().label(),
        "invalid-header"
    );

    // The version lives in the number quote's payload word, slot 4.
    let mut bad_version = bytes.clone();
    computerDataRecord_u16(&mut bad_version, 8, 2);
    assert_eq!(
        decode_pack(&bad_version).unwrap_err().label(),
        "unsupported-version"
    );
}

#[test]
fn refusal_truncation() {
    // The header states no count, so truncation is caught by the file length rather
    // than by a declared number agreeing with itself.
    let bytes = encode_pack(&[ONE_PLUS]).expect("fixture fits");
    assert_eq!(
        decode_pack(&bytes[..31]).unwrap_err().label(),
        "truncated-pack",
        "a partial header"
    );

    // A payload that is not a whole number of codelets is a length mismatch.
    let ragged = &bytes[..bytes.len() - 1];
    assert_eq!(
        decode_pack(ragged).unwrap_err().label(),
        "length-mismatch",
        "a payload cut mid-codelet"
    );
}

#[test]
fn implement_numericalQuantity_constituentUnit_after_cluster_decode() {
    let mut subtract = ONE_PLUS;
    subtract[2] = 2;
    subtract[5] = 9;
    subtract[7] = 0xabd2;
    let bytes = encode_pack(&[ONE_PLUS, subtract]).expect("fixtures fit");
    let pack = decode_pack(&bytes).expect("valid pack");

    assert_eq!(
        implement_numericalQuantity_arithmetic_cluster(&pack),
        Ok(vec![2, 0])
    );
}

#[test]
fn preserves_the_failed_constituentUnit_index() {
    let mut malformed = ONE_PLUS;
    malformed[7] = 0x1234;
    let bytes = encode_pack(&[ONE_PLUS, malformed]).expect("fixtures fit");
    let pack = decode_pack(&bytes).expect("valid pack");
    let error =
        implement_numericalQuantity_arithmetic_cluster(&pack).expect_err("unknown operator");

    assert_eq!(error.index, 1);
    assert_eq!(error.label(), "unsupported-operator");
}
