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

//! What the table holds and hands over: take and harvest in bounded batches,
//! a bounded table, and nothing left behind by an unwatch, a gone process or
//! an idle waiter.

use super::{harvest, key, Watches, TID, WATCH_CAP};
use crate::sockets::SocketKey;
use crate::watch::table::{Ready, Refused, READ, WRITE};

#[test]
fn take_hands_over_synchronously_and_leaves_nothing_outstanding() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let mut out = [Ready { token: 0, bits: 0 }; 4];
    assert_eq!(w.take(TID, 4, &mut out), (1, false));
    assert_eq!(w.outstanding(TID), None);
}

#[test]
fn harvest_stops_at_max_and_says_more_is_left() {
    let mut w = Watches::new();
    for h in 1..=5 {
        w.watch(key(h), READ, u64::from(h), TID, 0).unwrap();
        w.observe(key(h), READ);
    }
    let mut out = [Ready { token: 0, bits: 0 }; 8];
    let (seq, n, more) = w.harvest(TID, 3, &mut out).unwrap();
    assert_eq!((n, more), (3, true));
    let _ = w.arm(TID, seq);
    let (_, n, more) = w.harvest(TID, 3, &mut out).unwrap();
    assert_eq!((n, more), (2, false));
}

#[test]
fn unwatch_drops_what_was_pending_and_the_idle_waiter() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    assert!(w.unwatch(key(1)));
    assert!(harvest(&mut w, TID).is_none());
    assert_eq!((w.watching(), w.waiters()), (0, 0));
    assert!(!w.unwatch(key(1)), "twice");
}

#[test]
fn a_gone_process_leaves_nothing_behind() {
    let mut w = Watches::new();
    w.watch(SocketKey { pid: 40, handle: 1 }, READ, 1, TID, 0).unwrap();
    w.watch(SocketKey { pid: 41, handle: 1 }, READ, 2, TID + 1, 0).unwrap();
    w.forget(|k| k.pid == 40);
    assert_eq!((w.watching(), w.waiters()), (1, 1));
}

#[test]
fn the_table_is_bounded_and_refuses_past_it() {
    let mut w = Watches::new();
    for h in 0..WATCH_CAP as u32 {
        w.watch(SocketKey { pid: h, handle: 1 }, READ, 0, h, 0).unwrap();
    }
    assert_eq!(w.watch(SocketKey { pid: 9999, handle: 1 }, READ, 0, 1, 0), Err(Refused::Full));
    // Re-watching a socket already held still works at the bound.
    assert!(w.watch(SocketKey { pid: 0, handle: 1 }, WRITE, 0, 0, 0).is_ok());
}

/// Waiter slots cannot be held by threads that watch nothing: a waiter
/// goes with its last watch even with a doorbell out.
#[test]
fn a_waiter_watching_nothing_holds_no_slot() {
    let mut w = Watches::new();
    for t in 0..WATCH_CAP as u32 {
        w.watch(key(1), READ, 1, 2000 + t, 0).unwrap();
        w.observe(key(1), READ);
        harvest(&mut w, 2000 + t).unwrap();
        w.unwatch(key(1));
    }
    assert_eq!((w.watching(), w.waiters()), (0, 0));
    assert!(w.watch(key(2), READ, 2, TID, 0).is_ok());
}

#[test]
fn key_at_names_each_watched_key_and_nothing_else() {
    let mut w = Watches::new();
    let a = SocketKey { pid: 7, handle: 1 };
    let b = SocketKey { pid: 7, handle: 2 };
    w.watch(a, READ, 1, 70, 0).unwrap();
    w.watch(b, WRITE, 2, 70, 0).unwrap();
    w.unwatch(a);
    let keys: Vec<SocketKey> = (0..WATCH_CAP + 4).filter_map(|i| w.key_at(i)).collect();
    assert_eq!(keys, vec![b]);
}
