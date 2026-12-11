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

//! A reply reaches the session that handed out its block and no other
//! (NKA-2026-154): the key store of the capsule names the owner by serial,
//! the table finds the session by it, and a close lets go of both its keys
//! and its part-built replies, so a later session, on the same pid or not,
//! receives nothing meant for the one before.

use crate::destination_tests::{bind, hold, open};
use crate::reply::{Collected, REPLIES};
use crate::state::TABLE;
use crate::surb::keys::{held, remember, take};
use crate::surb::types::SURB_KEY_BYTES;

const A: u32 = 73;
const B: u32 = 74;

fn serial(pid: u32, id: u32) -> u64 {
    TABLE.lock().serial_of(pid, id).expect("the session is open")
}

/// A reply block key, and the digest a reply names it by.
fn key(n: u8) -> ([u8; SURB_KEY_BYTES], [u8; 32]) {
    let k = [n; SURB_KEY_BYTES];
    (k, *blake3::hash(&k).as_bytes())
}

/// What `route_reply` does with a payload naming `digest`: the key taken,
/// the body handed to the session that owns it, and that owner; or nothing.
fn route(digest: &[u8], body: &[u8]) -> Option<u64> {
    let (_key, owner) = take(digest)?;
    TABLE.lock().with_serial(owner, |s| s.push(body.to_vec()))?;
    Some(owner)
}

fn backlog(pid: u32, id: u32) -> usize {
    TABLE.lock().with_mut(pid, id, |s| s.backlog().0).unwrap_or(usize::MAX)
}

#[test]
fn a_reply_reaches_the_session_whose_block_it_came_back_on() {
    let _held = hold();
    let (a, b) = (open(A), open(B));
    let (sa, sb) = (serial(A, a), serial(B, b));
    let _ = (bind(A, a, 0xA1), bind(B, b, 0xB2));
    let ((ka, da), (kb, db)) = (key(0xA0), key(0xB0));
    remember(ka, sa);
    remember(kb, sb);
    assert_eq!(route(&da, b"for a"), Some(sa));
    assert_eq!((backlog(A, a), backlog(B, b)), (1, 0), "on the block of A: A only");
    assert_eq!(route(&db, b"for b"), Some(sb));
    assert_eq!((backlog(A, a), backlog(B, b)), (1, 1), "on the block of B: B only");
    TABLE.lock().close(A, a);
    TABLE.lock().close(B, b);
}

#[test]
fn a_reply_on_the_block_of_a_closed_session_is_dropped_and_its_keys_purged() {
    let _held = hold();
    let a = open(A);
    let sa = serial(A, a);
    let before = held();
    for n in 1..=3 {
        remember(key(n).0, sa);
    }
    assert_eq!(held(), before + 3);
    let first = crate::message::Fragment { set_id: 5, total: 2, current: 1 }.into_bytes(&[1; 40]);
    assert!(matches!(REPLIES.lock().collect(sa, &first, 0), Collected::Held));
    assert!(TABLE.lock().close(A, a));
    assert_eq!(held(), before, "every key of the closed session went with it");
    assert_eq!(REPLIES.lock().forget(sa), 0, "and its part-built reply");
    assert_eq!(route(&key(1).1, b"late"), None, "a reply on its block opens under nothing");
    assert!(nonos_libc::take_replies().is_empty(), "and is answered to nobody");
}

#[test]
fn a_new_session_after_a_close_receives_nothing_meant_for_the_old_one() {
    let _held = hold();
    let old = open(A);
    let s_old = serial(A, old);
    remember(key(0x41).0, s_old);
    TABLE.lock().close(A, old);
    let new = open(A);
    let s_new = serial(A, new);
    assert_ne!(s_new, s_old, "the same pid opens with a serial never handed out");
    assert_eq!(route(&key(0x41).1, b"old"), None, "its key went with the close");
    // A key kept for the old serial after the close still names nobody.
    remember(key(0x42).0, s_old);
    assert_eq!(route(&key(0x42).1, b"old"), None);
    assert_eq!(backlog(A, new), 0, "the new session received nothing");
    TABLE.lock().close(A, new);
}

#[test]
fn an_unknown_digest_is_dropped_with_no_answer() {
    let _held = hold();
    let a = open(A);
    let before = held();
    assert_eq!(route(&[0x33; 32], b"nobody"), None);
    assert_eq!(route(&[0x33; 16], b"short"), None);
    assert_eq!(held(), before, "no key was taken");
    assert_eq!(backlog(A, a), 0);
    assert!(nonos_libc::take_replies().is_empty(), "no answer went anywhere");
    TABLE.lock().close(A, a);
}
