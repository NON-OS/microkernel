// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What a watch tells and when: a rise in an asked-for direction once until
//! EAGAIN rearms it, HUP and ERR once unasked, and only READ or WRITE asked.

use super::{harvest, key, Watches, TID};
use crate::watch::table::{Armed, Ready, Refused, ERR, HUP, READ, WRITE};

#[test]
fn watch_answers_the_level_and_arms_only_what_is_not_ready() {
    let mut w = Watches::new();
    assert_eq!(w.watch(key(1), READ | WRITE, 7, TID, WRITE), Ok(WRITE));
    // Already writable: no doorbell for it, the reply said so.
    assert_eq!(w.observe(key(1), WRITE), None);
    // Readable rises: that is news.
    assert_eq!(w.observe(key(1), READ | WRITE), Some(TID));
    let (_, got, more) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 7, bits: READ }]);
    assert!(!more);
}

#[test]
fn a_rise_is_told_once_until_eagain_rearms_it() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    assert_eq!(w.observe(key(1), READ), Some(TID));
    let (seq, _, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    // Still readable, not re-armed: nothing new to say.
    assert_eq!(w.observe(key(1), READ), None);
    // The client read until EAGAIN: the next rise is news even though the
    // socket never stopped being readable between the two looks.
    w.rearm(key(1), READ);
    assert_eq!(w.observe(key(1), READ), Some(TID));
}

#[test]
fn rearm_only_covers_what_was_asked_for() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.rearm(key(1), WRITE);
    assert_eq!(w.observe(key(1), WRITE), None, "write was never asked for");
}

#[test]
fn hup_and_err_are_told_unasked_and_only_once() {
    let mut w = Watches::new();
    w.watch(key(1), WRITE, 3, TID, 0).unwrap();
    assert_eq!(w.observe(key(1), HUP), Some(TID));
    let (seq, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 3, bits: HUP }]);
    let _ = w.arm(TID, seq);
    assert_eq!(w.observe(key(1), HUP | ERR), None, "told already");
}

#[test]
fn a_hup_the_watch_reply_carried_is_not_told_again() {
    let mut w = Watches::new();
    assert_eq!(w.watch(key(1), READ, 3, TID, HUP), Ok(HUP));
    assert_eq!(w.observe(key(1), HUP), None);
}

#[test]
fn interest_must_be_read_or_write_and_nothing_else() {
    let mut w = Watches::new();
    assert_eq!(w.watch(key(1), 0, 1, TID, 0), Err(Refused::BadInterest));
    assert_eq!(w.watch(key(1), HUP, 1, TID, 0), Err(Refused::BadInterest));
    assert_eq!(w.watch(key(1), READ | 0x80, 1, TID, 0), Err(Refused::BadInterest));
}
