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

//! The two bounds a set is held to as its pieces land, not only when it
//! starts: a message may not outgrow MESSAGE_MAX on its later pieces, and
//! room made for a piece is never taken from the set that piece belongs to.

use crate::message::Fragment;
use crate::reply::{Collected, Reassembly, MESSAGE_MAX};

const OWNER: u64 = 7;

fn piece(set_id: i32, total: u8, current: u8, len: usize) -> Vec<u8> {
    Fragment { set_id, total, current }.into_bytes(&vec![current; len])
}

#[test]
fn a_set_whose_later_piece_outgrows_a_message_is_refused() {
    let mut pool = Reassembly::new();
    assert!(matches!(pool.collect(OWNER, &piece(1, 2, 1, 16), 0), Collected::Held));
    let big = piece(1, 2, 2, MESSAGE_MAX);
    assert!(matches!(pool.collect(OWNER, &big, 1), Collected::Refused));
}

#[test]
fn room_for_a_piece_is_never_made_from_its_own_set() {
    let mut pool = Reassembly::new();
    // Set 1 starts first, so it is the one heard from least recently.
    assert!(matches!(pool.collect(OWNER, &piece(1, 2, 1, 250_000), 0), Collected::Held));
    // Four sets start small and then grow, filling the pool near its bound.
    for set in 2..6 {
        let at = i64::from(set);
        assert!(matches!(pool.collect(OWNER, &piece(set, 3, 1, 1_000), at), Collected::Held));
        assert!(matches!(pool.collect(OWNER, &piece(set, 3, 2, 400_000), at), Collected::Held));
    }
    // The last piece of set 1 does not fit until another set goes.
    match pool.collect(OWNER, &piece(1, 2, 2, 250_000), 10) {
        Collected::Complete(msg) => assert_eq!(msg.len(), 500_000),
        _ => panic!("set 1 completes"),
    }
}
