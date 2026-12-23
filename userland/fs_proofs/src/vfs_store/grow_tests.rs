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

//! A file written a piece at a time up to the budget (grow.rs): copied a
//! few times, never once a piece, and never given more than half of the
//! room the other files could still use.

use crate::store::budget_size::limit;
use crate::store::grow::grow;

const PIECE: usize = 4096;

/// Grows a new file `PIECE` bytes at a time until refused, with `others`
/// held by the other files: its length and how many times it moved.
fn filled(others: usize) -> (usize, usize) {
    let (mut data, mut moves, mut cap) = (Vec::new(), 0, 0);
    loop {
        let want = data.len() + PIECE;
        if grow(&mut data, want, others).is_err() {
            break;
        }
        if data.capacity() != cap {
            (moves, cap) = (moves + 1, data.capacity());
        }
        data.resize(want, 0);
    }
    (data.len(), moves)
}

#[test]
fn a_file_filled_to_the_budget_in_small_pieces_moves_a_few_times() {
    let (len, moves) = filled(0);
    assert!(len + PIECE > limit() && len <= limit(), "filled to {len} of {}", limit());
    assert!(moves <= 64, "moved {moves} times");
}

#[test]
fn past_doubling_it_takes_at_most_half_the_room_left() {
    let mut data = vec![0u8; 96 << 20];
    data.shrink_to_fit();
    let want = data.len() + PIECE;
    let room = limit();
    assert!(data.capacity() * 2 > room, "doubling must not fit for this check");
    assert!(grow(&mut data, want, 0).is_ok());
    assert!(data.capacity() >= want);
    assert!(data.capacity() <= want + (room - want) / 2, "took {}", data.capacity());
}

#[test]
fn nothing_past_the_budget_is_given() {
    let mut data = Vec::new();
    assert!(grow(&mut data, limit() + 1, 0).is_err());
    assert_eq!(data.capacity(), 0);
}
