// NONOS Operating System (AGPL-3.0-or-later)
//! The channel HID bytes cross from the driver of MTP to the HID capsule:
//! records come out whole, in order, read back by the parser of the reader; a
//! record that does not fit is refused whole and counted, and the reader
//! sees the gap in the sequence; a buffer too small leaves the record.

use crate::apple::hid_relay::*;

#[test]
fn records_come_out_whole_and_in_order() {
    let mut r = Relay::default();
    assert!(r.push(KIND_DESCRIPTOR, 2, &[0x05, 0x01, 0x09, 0x06]));
    assert!(r.push(KIND_REPORT, 2, &[1, 0, 4, 0, 0, 0, 0, 0]));
    let mut out = [0u8; 64];
    let n = r.pop(&mut out).unwrap();
    assert_eq!(record(&out[..n]), Some((KIND_DESCRIPTOR, 2, 0, &[0x05, 0x01, 0x09, 0x06][..])));
    let n = r.pop(&mut out).unwrap();
    assert_eq!(record(&out[..n]).map(|r| (r.0, r.2, r.3.len())), Some((KIND_REPORT, 1, 8)));
    assert_eq!(r.pop(&mut out), None);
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
    let mut small = [0u8; 16];
    assert_eq!(r.pop(&mut small), None, "a buffer too small leaves it");
    let mut out = vec![0u8; HDR + BYTES_MAX];
    let n = r.pop(&mut out).unwrap();
    assert_eq!(record(&out[..n]).unwrap().3, &big[..]);
    let n = r.pop(&mut out).unwrap();
    assert_eq!(record(&out[..n]).map(|r| r.2), Some(4), "the sequence shows three refused");
}

#[test]
fn the_reader_refuses_a_record_out_of_form() {
    assert_eq!(record(&[2, 1, 4, 0, 0, 0, 0]), None, "short header");
    assert_eq!(record(&[2, 1, 4, 0, 0, 0, 0, 0, 1, 2, 3]), None, "short bytes");
    assert_eq!(record(&[3, 1, 0, 0, 0, 0, 0, 0]), None, "no such kind");
    assert_eq!(record(&[2, 1, 0xfd, 0xff, 0, 0, 0, 0]), None, "past the longest");
}
