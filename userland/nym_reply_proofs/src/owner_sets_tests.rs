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

//! What is held for a session is held by its serial (NKA-2026-154): a set of
//! fragments never takes a piece opened under the key of another owner, the
//! key store answers the owner with the key and forgets one owner alone, and
//! the resend ledger keeps the fragments of every recipient still bound.

use crate::ack_ledger::{Ledger, LEDGER_RECIPIENT};
use crate::message::{pad_to_packets, Fragment};
use crate::reply::{reply_body, Collected, Reassembly, TAG_REPLY_DATA, TYPE_REPLY};
use crate::surb::store::KeyStore;

const WIDTH: usize = 1604;

/// The fragments an exit sends `body` back as, under set id `set_id`.
fn fragments_of(body: &[u8], set_id: i32) -> Vec<Vec<u8>> {
    let mut message = vec![TYPE_REPLY, TAG_REPLY_DATA];
    message.extend_from_slice(body);
    let padded = pad_to_packets(message, WIDTH).expect("a real width pads");
    let total = (padded.len() / WIDTH) as u8;
    let place = |(i, chunk): (usize, &[u8])| {
        Fragment { set_id, total, current: (i + 1) as u8 }.into_bytes(chunk)
    };
    padded.chunks(WIDTH).enumerate().map(place).collect()
}

#[test]
fn a_fragment_set_never_mixes_owners() {
    let (mine, theirs) = (vec![0xAA; 3000], vec![0xBB; 3000]);
    let (a, b) = (fragments_of(&mine, 9), fragments_of(&theirs, 9));
    assert_eq!((a.len(), b.len()), (2, 2), "two pieces each, under one set id");
    let mut pool = Reassembly::new();
    assert!(matches!(pool.collect(1, &a[0], 0), Collected::Held));
    // The second piece of the same set id, opened under the key of owner 2,
    // starts a set of its own rather than completing the one of owner 1.
    assert!(matches!(pool.collect(2, &b[1], 0), Collected::Held));
    assert_eq!(pool.pending(), 2);
    let Collected::Complete(whole) = pool.collect(1, &a[1], 0) else {
        panic!("owner 1 completes with its own piece");
    };
    assert_eq!(reply_body(&whole), Some(&mine[..]), "nothing of owner 2 in it");
    assert!(
        matches!(pool.collect(2, &b[0], 0), Collected::Complete(_)),
        "a set done for owner 1 is no copy for owner 2"
    );
    assert!(matches!(pool.collect(3, &a[0], 0), Collected::Held));
    assert_eq!(pool.forget(3), 1, "a closed owner takes its sets with it");
    assert_eq!((pool.pending(), pool.held_bytes()), (0, 0));
}

#[test]
fn the_key_store_names_the_owner_and_forgets_one_owner_alone() {
    let mut store = KeyStore::new();
    for n in 0..6u8 {
        store.remember([n; 16], [n; 32], 1 + u64::from(n % 2));
    }
    assert_eq!(store.take(&[3; 32]), Some(([3; 16], 2)));
    assert_eq!(store.forget(1), 3, "the three keys of owner 1");
    assert_eq!(store.take(&[0; 32]), None, "gone with its owner");
    assert_eq!(store.take(&[5; 32]), Some(([5; 16], 2)), "owner 2 keeps its own");
    assert_eq!(store.len(), 1);
}

#[test]
fn the_ledger_keeps_the_fragments_of_every_recipient_still_bound() {
    const X: [u8; LEDGER_RECIPIENT] = [0xA1; LEDGER_RECIPIENT];
    const Y: [u8; LEDGER_RECIPIENT] = [0xB2; LEDGER_RECIPIENT];
    let mut ledger = Ledger::new();
    ledger.sent([0, 0, 0, 1, 1], X, vec![1; 8], 0, 1_000, 1);
    ledger.sent([0, 0, 0, 2, 1], Y, vec![2; 8], 0, 1_000, 1);
    let mut out = Vec::new();
    let swept = ledger.due(1_000, &[X, Y], Some(&X), &mut out);
    assert_eq!((out.len(), swept.stale), (1, 0), "the one for Y waits for its own turn");
    let swept = ledger.due(1_000, &[X, Y], Some(&Y), &mut out);
    assert_eq!((out.len(), swept.stale), (2, 0));
    assert!(ledger.is_empty());
}
