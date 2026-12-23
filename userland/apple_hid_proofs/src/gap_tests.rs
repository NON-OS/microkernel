// NONOS Operating System (AGPL-3.0-or-later)
//! Records lost, cut or out of form: no key stays down that the driver
//! cannot say is down.

use crate::hid_record::{BYTES_MAX, HDR, KIND_DESCRIPTOR, KIND_REPORT};
use crate::interfaces::Interfaces;
use crate::model::keyboard::*;
use crate::model::mac::{events, Mac, KEYBOARD_AT};

fn record(kind: u8, iface: u8, seq: u32, bytes: &[u8]) -> Vec<u8> {
    let len = (bytes.len() as u16).to_le_bytes();
    let head = [kind, iface, len[0], len[1]];
    [&head[..], &seq.to_le_bytes(), bytes].concat()
}

#[test]
fn a_gap_releases_every_key_before_the_next_record() {
    let mut mac = Mac::up();
    mac.hold(LEFT_SHIFT, &[A]);
    mac.report(KEYBOARD_AT, &media(VOLUME_UP));
    assert_eq!(mac.turn().len(), 2);
    mac.lose_one();
    assert_eq!(mac.turn().len(), 0, "seen only when the next record comes");
    mac.hold(0, &[B]);
    let seen = mac.turn();
    assert_eq!(seen[0], "-A");
    assert!(seen[1].starts_with('-'), "the media key too: {seen:?}");
    assert_eq!(seen[2..], ["+b"]);
    assert_eq!(mac.driver.interfaces.counts.gaps, 1);
}

#[test]
fn no_gap_is_seen_where_none_is_or_where_the_sequence_wraps() {
    let _ = Mac::off();
    let mut i = Interfaces::default();
    i.take(&record(KIND_DESCRIPTOR, 1, u32::MAX - 1, KEYBOARD));
    i.take(&record(KIND_REPORT, 1, u32::MAX, &keys(0, &[A])));
    i.take(&record(KIND_REPORT, 1, 0, &keys(0, &[A, B])));
    i.take(&record(KIND_REPORT, 1, 1, &keys(0, &[B])));
    assert_eq!(events(), ["+a", "+b", "-a"]);
    assert_eq!(i.counts, Default::default());
}

#[test]
fn a_report_too_short_releases_every_key() {
    let whole = keys(0, &[A, B]);
    for cut in 0..9 {
        let mut mac = Mac::up();
        mac.hold(0, &[A]);
        mac.report(KEYBOARD_AT, &whole[..cut]);
        assert_eq!(mac.turn(), ["+a", "-a"], "cut at {cut}");
        assert_eq!(mac.driver.interfaces.counts.refused, 1);
        mac.hold(0, &[B]);
        assert_eq!(mac.turn(), ["+b"], "and the next is read");
    }
}

#[test]
fn a_media_report_too_short_releases_every_key() {
    let mut mac = Mac::up();
    mac.hold(0, &[A]);
    mac.report(KEYBOARD_AT, &[MEDIA_ID]);
    assert_eq!(mac.turn(), ["+a", "-a"]);
}

#[test]
fn a_record_cut_or_out_of_form_releases_every_key() {
    let whole = record(KIND_REPORT, 1, 2, &keys(0, &[A, B]));
    let mut other_kind = whole.clone();
    other_kind[0] = 3;
    let past_the_longest = record(KIND_REPORT, 1, 2, &vec![0; BYTES_MAX + 1]);
    let cuts = (0..whole.len()).map(|n| whole[..n].to_vec());
    for bad in cuts.chain([other_kind, past_the_longest]) {
        let _ = Mac::off();
        let mut i = Interfaces::default();
        i.take(&record(KIND_DESCRIPTOR, 1, 0, KEYBOARD));
        i.take(&record(KIND_REPORT, 1, 1, &keys(0, &[A])));
        i.take(&bad);
        assert_eq!(events(), ["+a", "-a"], "{} bytes", bad.len());
        assert_eq!(i.counts.refused, 1);
        i.take(&whole);
        assert_eq!(events(), ["+a", "+b"], "and the next is read");
    }
}

#[test]
fn the_longest_record_is_read_whole_and_the_next_follows() {
    let mut mac = Mac::up();
    let mut long = vec![0; BYTES_MAX];
    long[..10].copy_from_slice(&keys(0, &[A]));
    mac.report(KEYBOARD_AT, &long);
    mac.hold(0, &[]);
    assert_eq!(mac.turn(), ["+a", "-a"]);
    assert_eq!(mac.driver.interfaces.counts, Default::default());
    assert_eq!(crate::read::buffer().len(), HDR + BYTES_MAX);
}
