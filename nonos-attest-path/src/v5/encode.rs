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

//! The v5 trailer for one slot of a tree enrolled with `leaf_at` leaves.

use alloc::vec::Vec;

use super::path::{DEPTH_V5, MAGIC_V5};
use crate::tree::Tree;

/// The `NZKPATH2` trailer for `slot` of `tree`, whose depth must be 8. The
/// v1 path layout is the same past the magic, and its direction bits are the
/// slot.
pub fn encode_v5(tree: &Tree, slot: u8) -> Option<Vec<u8>> {
    let mut t = tree.trailer(slot as usize)?;
    if t.get(8).copied()? as usize != DEPTH_V5 {
        return None;
    }
    t.get_mut(..8)?.copy_from_slice(&MAGIC_V5);
    Some(t)
}
