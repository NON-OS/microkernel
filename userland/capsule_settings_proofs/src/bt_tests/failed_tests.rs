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
    assert_eq!(p.failed, Some(Failed { reason: 0x04, by_peer: true, lost: false }));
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

#[test]
fn a_failure_goes_to_serial_once_a_pairing() {
    use crate::bluetooth::panel::{pairing_news, Panel};
    let mut p = Panel::new();
    p.failed = Some(Failed { reason: 0x04, by_peer: true, lost: false });
    assert_eq!(pairing_news(&mut p), None, "nothing before the page asked");
    let mut p = answered(IDLE, 0);
    assert_eq!(pairing_news(&mut p), None, "none failed");
    assert!(p.took_failed(&[0x04, 1]));
    let said = ("The device refused: ", "the digits did not match");
    assert_eq!(pairing_news(&mut p), Some(said));
    assert_eq!(pairing_news(&mut p), None, "said once, not each poll");
    assert!(p.took_failed(&[0, 0]));
    assert_eq!(pairing_news(&mut p), None, "a new window cleared it");
    assert!(p.took_failed(&[0x04, 1]));
    assert_eq!(pairing_news(&mut p), Some(said), "the same failure again is a new pairing");
    assert!(p.took_failed(&[0x0c, 0]));
    assert_eq!(pairing_news(&mut p), Some(("Failed: ", "the numbers did not match")));
}

#[test]
fn a_window_that_ran_out_goes_to_serial_once() {
    use crate::bluetooth::panel::pairing_news;
    let mut p = answered(IDLE, 0);
    p.window_closed = true;
    assert_eq!(pairing_news(&mut p), Some(("", "the pairing window closed")));
    assert_eq!(pairing_news(&mut p), None);
    p.window_closed = false;
    assert_eq!(pairing_news(&mut p), None, "the next PAIR opened it");
    p.window_closed = true;
    assert_eq!(pairing_news(&mut p), Some(("", "the pairing window closed")));
}

#[test]
fn the_poll_says_the_news_after_it_looks() {
    let src = include_str!("../../../capsule_settings/src/bluetooth/service/poll.rs");
    let poll = &src[src.find("pub fn poll(").expect("poll")..];
    let look = poll.find("look(p, full);").expect("looks first");
    let news = poll.find("pairing_news(p)").expect("then the news");
    assert!(look < news);
    assert!(poll.contains("Line::new(b\"SETTINGS\").text(b\"Bluetooth: pairing: \")"));
}

#[test]
fn a_refused_change_says_what_to_do_in_plain_words() {
    use crate::bluetooth::panel::refused;
    use nonos_bt_proto::ops::{E_INVAL, E_IO};
    assert_eq!(refused(E_IO), "Saved pairings could not be changed; try again");
    assert_eq!(refused(E_INVAL), "Bluetooth could not do that; try again");
    for status in [E_IO, E_INVAL, -1, -2, -13, -16, -22, 0] {
        assert!(refused(status).len() <= CAP);
    }
}
