// NONOS Operating System (AGPL-3.0-or-later)
//! The channel HID bytes cross from the driver of MTP to the HID capsule:
//! records come out whole, in order, read back by the parser of the reader; a
//! record that does not fit is refused whole and counted, and the reader
//! sees the gap in the sequence; a buffer too small leaves the record.

use crate::apple::hid_record::record;
use crate::apple::hid_relay::*;

#[test]
fn records_come_out_whole_and_in_order() {
    let mut r = Relay::default();
    assert!(r.push(KIND_DESCRIPTOR, 2, &[0x05, 0x01, 0x09, 0x06]));
    assert!(r.push(KIND_REPORT, 2, &[1, 0, 4, 0, 0, 0, 0, 0]));
    let out = r.take(64).unwrap();
    assert_eq!(record(&out), Some((KIND_DESCRIPTOR, 2, 0, &[0x05, 0x01, 0x09, 0x06][..])));
    let out = r.take(64).unwrap();
    assert_eq!(record(&out).map(|r| (r.0, r.2, r.3.len())), Some((KIND_REPORT, 1, 8)));
    assert_eq!(r.take(64), Err(TakeError::Empty));
}

#[test]
fn a_record_that_does_not_fit_is_refused_whole_and_leaves_a_gap() {
    let mut r = Relay::default();
    let big = vec![7u8; BYTES_MAX];
    assert!(r.push(KIND_REPORT, 3, &big));
    assert!(!r.push(KIND_REPORT, 3, &big), "no room");
    assert!(!r.push(KIND_REPORT, 3, &vec![0; BYTES_MAX + 1]), "too long");
    assert!(!r.push(9, 3, &[1]), "no such kind");
    assert!(r.push(KIND_REPORT, 3, &[1, 2]));
    assert_eq!(r.refused, 3);
    for room in [0, 16, HDR + BYTES_MAX - 1] {
        assert_eq!(r.take(room), Err(TakeError::TooSmall), "room of {room} leaves it");
    }
    let out = r.take(HDR + BYTES_MAX).unwrap();
    assert_eq!(record(&out).unwrap().3, &big[..]);
    let out = r.take(HDR + 2).unwrap();
    assert_eq!(record(&out).map(|r| r.2), Some(4), "the sequence shows three refused");
}

#[test]
fn the_reader_refuses_a_record_out_of_form() {
    assert_eq!(record(&[2, 1, 4, 0, 0, 0, 0]), None, "short header");
    assert_eq!(record(&[2, 1, 4, 0, 0, 0, 0, 0, 1, 2, 3]), None, "short bytes");
    assert_eq!(record(&[3, 1, 0, 0, 0, 0, 0, 0]), None, "no such kind");
    assert_eq!(record(&[2, 1, 0xfd, 0xff, 0, 0, 0, 0]), None, "past the longest");
}

#[test]
fn a_feature_report_is_carried_as_one() {
    let mut r = Relay::default();
    assert!(r.push(KIND_FEATURE, 3, &[0xd9, 1]));
    let out = r.take(64).unwrap();
    assert_eq!(record(&out), Some((KIND_FEATURE, 3, 0, &[0xd9, 1][..])));
}
