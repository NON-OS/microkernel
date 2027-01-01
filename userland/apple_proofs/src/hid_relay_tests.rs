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

/// Everything `reader` is given, as (kind, interface, bytes).
pub fn all(r: &mut Relay, reader: u32) -> Vec<(u8, u8, Vec<u8>)> {
    r.read_by(reader);
    std::iter::from_fn(|| r.take(HDR + BYTES_MAX).ok())
        .map(|out| record(&out).map(|(k, i, _, b)| (k, i, b.to_vec())).unwrap())
        .collect()
}

#[test]
fn a_later_reader_is_given_the_latest_the_interfaces_said_and_no_old_report() {
    let mut r = Relay::default();
    r.push(KIND_DESCRIPTOR, 1, &[1]);
    r.push(KIND_DESCRIPTOR, 3, &[2]);
    r.push(KIND_FEATURE, 3, &[0xd9]);
    r.push(KIND_DESCRIPTOR, 1, &[4, 4]);
    assert_eq!(all(&mut r, 7).len(), 4, "the first reader reads what was offered");
    r.push(KIND_REPORT, 1, &[9]);
    let said = [(KIND_DESCRIPTOR, 3, vec![2]), (KIND_FEATURE, 3, vec![0xd9])];
    let said = [&said[..], &[(KIND_DESCRIPTOR, 1, vec![4, 4])]].concat();
    for later in [8, 7, 9] {
        assert_eq!(all(&mut r, later), said);
        r.push(KIND_REPORT, 1, &[9]);
        assert_eq!(all(&mut r, later), [(KIND_REPORT, 1, vec![9])], "said once to each");
    }
}

#[test]
fn what_is_kept_is_bounded_and_leaves_room_for_reports() {
    let mut r = Relay::default();
    r.read_by(1);
    for iface in 0..=255 {
        r.push(KIND_DESCRIPTOR, iface, &vec![iface; 1000]);
        r.push(KIND_DESCRIPTOR, iface, &vec![iface; 1000]);
    }
    r.read_by(2);
    assert!(r.push(KIND_REPORT, 0, &vec![0; CAPACITY / 2 - HDR]));
    assert_eq!(all(&mut r, 2).len(), CAPACITY / 2 / (HDR + 1000) + 1);
}

#[test]
fn an_interface_said_while_the_channel_was_full_is_told_to_the_next_reader() {
    let mut r = Relay::default();
    r.read_by(1);
    while r.push(KIND_REPORT, 0, &[0; 1000]) {}
    assert!(!r.push(KIND_DESCRIPTOR, 1, &[0; 1000]));
    assert_eq!(all(&mut r, 2), [(KIND_DESCRIPTOR, 1, vec![0; 1000])]);
}

#[test]
fn the_headers_count_toward_what_is_kept() {
    let mut r = Relay::default();
    r.read_by(1);
    let len = 121;
    for iface in 0..=255 {
        r.push(KIND_DESCRIPTOR, iface, &vec![0; len]);
        r.push(KIND_FEATURE, iface, &vec![0; len]);
    }
    assert_eq!(all(&mut r, 2).len(), CAPACITY / 2 / (HDR + len));
}
