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
//! Reading the process table whole. Pure, and proven on the host
//! (kernel_proofs::attest_whole).
//!
//! The kernel writes min(room, entries) and says only that count back, so a
//! read with no room to spare cannot tell a full table from a longer one;
//! verdicts and the caller lookup covered a prefix (NKA-2026-093). A read is
//! taken as whole only when the kernel left room unused; one that filled its
//! room is taken again with twice the room, a few times, then given up.

use alloc::vec::Vec;

/// Room beyond the count the kernel last gave, for entries made between.
pub const SLACK: usize = 16;
/// Reads tried before the table is given up as moving too fast to read.
pub const TRIES: usize = 4;

/// Every entry of the table: `total` asks the kernel how many there are, and
/// `read(room)` reads at most `room` of them. `None` when either is not
/// answered or the table outgrew every read.
pub fn read_whole<E>(
    total: impl FnOnce() -> Option<usize>,
    mut read: impl FnMut(usize) -> Option<Vec<E>>,
) -> Option<Vec<E>> {
    let mut room = total()?.checked_add(SLACK)?;
    for _ in 0..TRIES {
        let entries = read(room)?;
        if entries.len() < room {
            return Some(entries);
        }
        room = room.checked_mul(2)?;
    }
    None
}
