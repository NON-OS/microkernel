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

//! One doorbell out per waiter until its ARM: a lost doorbell is handed over
//! again, an acked one is not, and a doorbell number is never reused.

use super::{harvest, key, take_all, Watches, TID};
use crate::watch::table::{Armed, Ready, READ, WRITE};

#[test]
fn one_doorbell_is_outstanding_per_waiter_until_its_arm() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.watch(key(2), READ, 2, TID, 0).unwrap();
    assert_eq!(w.observe(key(1), READ), Some(TID));
    let (seq, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got.len(), 1);
    // A second socket becomes ready while the first doorbell is out: it is
    // queued, and no second doorbell is due.
    assert_eq!(w.observe(key(2), READ), None);
    assert!(harvest(&mut w, TID).is_none(), "one outstanding at a time");
    // ARM lets it go, and the queued one is there to hand over.
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    let (seq2, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 2, bits: READ }]);
    assert_ne!(seq, seq2);
}

#[test]
fn another_threads_arm_touches_nothing() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (seq, _, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(w.arm(TID + 1, seq), Armed::Unknown, "another thread's seq");
    assert_eq!(w.outstanding(TID), Some(seq));
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    assert_eq!(w.arm(TID, seq), Armed::Resent, "the same ARM twice owes nothing");
    assert_eq!(take_all(&mut w, TID), vec![], "and hands nothing back");
}

/// The kernel drops a doorbell that lands while its thread waits on a
/// the reply of the call. The client then ARMs with a seq that is not the one out,
/// and what that doorbell carried comes back in the reply.
#[test]
fn a_lost_doorbell_is_handed_over_again_by_the_next_arm() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.watch(key(2), WRITE, 2, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (_lost, _, _) = harvest(&mut w, TID).unwrap();
    w.observe(key(2), WRITE);
    assert_eq!(w.arm(TID, 0), Armed::Resent);
    assert_eq!(w.outstanding(TID), None);
    assert_eq!(
        take_all(&mut w, TID),
        vec![Ready { token: 1, bits: READ }, Ready { token: 2, bits: WRITE }]
    );
}

/// An ARM for the doorbell that did arrive clears what it carried: nothing
/// is handed over twice.
#[test]
fn an_acked_doorbell_is_not_handed_over_again() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (seq, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 1, bits: READ }]);
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    assert_eq!(take_all(&mut w, TID), vec![]);
}

/// Found by the model run: a waiter dropped and made again started its
/// numbers over, so an ARM for an old doorbell could clear a new one.
#[test]
fn a_doorbell_number_is_never_handed_out_twice() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (first, _, _) = harvest(&mut w, TID).unwrap();
    w.unwatch(key(1));
    assert_eq!(w.waiters(), 0, "nothing watched, nothing kept");
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (second, _, _) = harvest(&mut w, TID).unwrap();
    assert_ne!(first, second);
    assert_eq!(w.arm(TID, first), Armed::Resent, "an old ARM never vouches for a new doorbell");
    assert_eq!(take_all(&mut w, TID), vec![Ready { token: 1, bits: READ }]);
}

#[test]
fn an_empty_harvest_leaves_no_doorbell_outstanding() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    assert!(harvest(&mut w, TID).is_none(), "nothing is ready, so nothing goes");
    assert_eq!(w.observe(key(1), READ), Some(TID), "the next rise is still due at once");
    assert!(harvest(&mut w, TID).is_some());
}
