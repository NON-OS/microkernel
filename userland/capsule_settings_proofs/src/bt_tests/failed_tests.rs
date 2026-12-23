// NONOS Operating System (AGPL-3.0-or-later)
//! Why the last pairing failed, as FAILED says and the page words it: a
//! reason a person can act on, who stopped it, every line within the row,
//! and the page asking each time it looks.

use super::fixture::answered;
use crate::bluetooth::panel::{failed_by, failed_words};
use crate::text::valbuf::CAP;
use nonos_bt_proto::ops::IDLE;
use nonos_bt_proto::Failed;

#[test]
fn the_page_takes_the_last_failure_and_that_none_failed() {
    let mut p = answered(IDLE, 0);
    assert!(p.took_failed(&[0x04, 1]));
    assert_eq!(p.failed, Some(Failed { reason: 0x04, by_peer: true }));
    assert!(p.took_failed(&[0, 0]));
    assert_eq!(p.failed, None, "a new window cleared it");
    assert!(!p.took_failed(&[0x04, 7]), "not a FAILED reply");
}

#[test]
fn each_reason_reads_as_what_happened() {
    assert_eq!(failed_words(0x04), "the digits did not match");
    assert_eq!(failed_words(0x0c), "the numbers did not match");
    assert_eq!(failed_words(0x01), "the passkey was not typed");
    assert_eq!(failed_words(0x09), "too many tries; wait, then retry");
    assert_eq!(failed_words(0x05), "the device does not pair");
    assert_eq!(failed_words(0x08), "the pairing stopped");
    assert_eq!(failed_by(true), "The device refused: ");
    assert_eq!(failed_by(false), "Failed: ");
}

#[test]
fn every_line_fits_the_row() {
    for reason in 0..=0x0f {
        for by_peer in [false, true] {
            let line = [failed_by(by_peer), failed_words(reason)].concat();
            assert!(line.len() <= CAP, "{line}");
        }
    }
}

#[test]
fn the_page_asks_why_each_time_it_looks() {
    let poll = include_str!("../../../capsule_settings/src/bluetooth/service/poll.rs");
    let passkey = poll.find("ask(p, OP_PASSKEY, &mut rx, Panel::took_asked)").expect("passkey");
    let failed = poll.find("ask(p, OP_FAILED, &mut rx, Panel::took_failed)").expect("failed");
    let listed = poll.find("p.listed_ms = Some(now);").expect("the slower asks");
    assert!(passkey < failed && failed < listed);
}
