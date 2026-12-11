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

//! `Assembly`: the fragments of one set held by position, with the owner it is
//! rebuilt for, count, bytes held and the time the last one arrived.

use alloc::vec::Vec;

/// Fragments of one message, held until all of them have arrived.
pub struct Assembly {
    /// The serial of the session the set is rebuilt for. A set id is chosen
    /// by the far end, so two owners may meet the same one; a set is named
    /// by both, and a fragment of one owner never lands in a set of another.
    pub(super) owner: u64,
    pub(super) set_id: i32,
    pub(super) total: u8,
    pub(super) pieces: Vec<Option<Vec<u8>>>,
    pub(super) held: u8,
    /// Payload bytes held across the pieces, so the pool can be bounded by
    /// what it holds rather than by how many sets it names.
    pub(super) bytes: usize,
    /// When the last fragment of this set arrived. A set that has heard
    /// nothing for long enough is not going to complete.
    pub(super) touched_ms: i64,
}

impl Assembly {
    pub(super) fn new(owner: u64, set_id: i32, total: u8, now_ms: i64) -> Self {
        let mut pieces = Vec::with_capacity(total as usize);
        pieces.resize_with(total as usize, || None);
        Self { owner, set_id, total, pieces, held: 0, bytes: 0, touched_ms: now_ms }
    }

    /// Whether this holds fragments of `set_id` for `owner`.
    pub fn holds(&self, owner: u64, set_id: i32) -> bool {
        self.owner == owner && self.set_id == set_id
    }
}
