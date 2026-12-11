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
//! The arguments of sync_file_range, checked in the Linux order. Pure, so
//! the host proofs hold it.

pub const WAIT_BEFORE: u64 = 1;
pub const WRITE: u64 = 2;
pub const WAIT_AFTER: u64 = 4;

/// Whether the call writes anything out, or None for EINVAL: a flag past
/// the three, a negative offset, or a range whose end is negative or
/// wraps. Only WRITE starts a write; the two waits wait on writes already
/// started, and every write here finishes inside the call that made it.
pub fn writes(offset: u64, nbytes: u64, flags: u64) -> Option<bool> {
    if flags & !(WAIT_BEFORE | WRITE | WAIT_AFTER) != 0 {
        return None;
    }
    let end = offset.wrapping_add(nbytes) as i64;
    if (offset as i64) < 0 || end < 0 || (end as u64) < offset {
        return None;
    }
    Some(flags & WRITE != 0)
}
