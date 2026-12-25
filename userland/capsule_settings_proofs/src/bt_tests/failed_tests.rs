// NONOS Operating System (AGPL-3.0-or-later)
//! Why the last pairing failed, as FAILED says and the page words it: a
//! reason a person can act on, who stopped it, every line within the row,
//! and the page asking each time it looks.

use super::fixture::answered;
use crate::bluetooth::panel::failed_line;
use crate::bluetooth::panel::said::{failed_by, failed_words, lost_line, LOST_BY};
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
    assert!(p.took_failed(&[0x08, 2]));
    assert_eq!(p.failed, Some(Failed { reason: 0x08, by_peer: false, lost: true }));
}

#[test]
fn each_reason_reads_as_what_happened() {
    assert_eq!(failed_words(0x04), "the digits did not match");
    assert_eq!(failed_words(0x0c), "the numbers did not match");
    assert_eq!(failed_words(0x01), "no passkey was typed");
    assert_eq!(failed_words(0x09), "too many tries; wait");
    assert_eq!(failed_words(0x05), "the device would not pair");
    assert_eq!(failed_words(0x08), "the pairing stopped");
    assert_eq!(failed_by(true), "Refused: ");
    assert_eq!(failed_by(false), "Failed: ");
}

#[test]
fn every_line_fits_the_row() {
    for reason in 0..=0xff {
        for (by_peer, lost) in [(false, false), (true, false), (false, true)] {
            for passkey in [false, true] {
                let (by, words) = failed_line(Failed { reason, by_peer, lost }, passkey);
                let line = [by, words].concat();
                assert!(line.len() <= CAP, "{line}");
            }
        }
    }
}

/// A mismatch is a wrong passkey only when this window asked for one: in
/// a pairing that showed or took digits. Otherwise the words stay.
#[test]
fn a_mismatch_after_a_passkey_reads_as_a_wrong_passkey() {
    let digits = Failed { reason: 0x04, by_peer: true, lost: false };
    assert_eq!(failed_line(digits, true), ("Failed: ", "the passkey was wrong"), "not a refusal");
    assert_eq!(failed_line(digits, false), ("Refused: ", "the digits did not match"));
    let mut p = answered(IDLE, 0);
    assert!(p.took_asked(&nonos_bt_proto::Asked::Show(123_456).write()));
    assert!(p.took_asked(&nonos_bt_proto::Asked::None.write()));
    assert!(p.passkey_asked, "kept once the question has gone");
    let pair = crate::bluetooth::panel::Request::new(nonos_bt_proto::ops::OP_PAIR, &[]);
    p.did(&pair, nonos_bt_proto::ops::E_OK, 1_000);
    assert!(!p.passkey_asked, "a new window starts afresh");
}

/// A device that stopped answering mid-pairing reads as out of range or
/// off, which is what a person can fix; a device that hung up refused.
#[test]
fn a_device_lost_mid_pairing_reads_as_out_of_range() {
    for reason in [0x08, 0x22, 0x3e] {
        assert_eq!(lost_line(reason), (LOST_BY, "out of range or switched off"), "{reason:#x}");
    }
    assert_eq!(lost_line(0x13), ("Refused: ", "it stopped pairing"));
    assert_eq!(lost_line(0x05), (LOST_BY, "the link dropped"));
    let gone = Failed { reason: 0x08, by_peer: false, lost: true };
    assert_eq!(failed_line(gone, true), lost_line(0x08), "a passkey asked changes nothing");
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
    let said = ("Refused: ", "the digits did not match");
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
    assert_eq!(refused(E_IO), "Pairings not saved; try again");
    assert_eq!(refused(E_INVAL), "Could not do that; try again");
    for status in [E_IO, E_INVAL, -1, -2, -13, -16, -22, 0] {
        assert!(refused(status).len() <= CAP);
    }
}
