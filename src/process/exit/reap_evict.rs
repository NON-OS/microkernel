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

//! Which kept exit status goes when the log is full (NKA-2026-047). A
//! the statuses of the parent wait for its MkWait, so the exits of another process must
//! never push them out: each parent keeps up to PER_PARENT, and only a
//! parent over that loses its own oldest. The whole log holds TOTAL, and
//! full it lets go of the oldest anywhere. The status of a thread goes before a
//! the either way of the process: its parent rarely waits for it. Pure, so the host
//! proofs hold it.

/// The statuses one parent keeps before its own oldest goes.
pub(super) const PER_PARENT: usize = 64;
/// The statuses the whole log keeps.
pub(super) const TOTAL: usize = 1024;

/// One kept status: the pid, its parent, the order it was kept in, and
/// whether it is that of a thread.
pub(super) type Kept = (u32, u32, u64, bool);

/// The pid to let go of before keeping one more status for `parent`, or
/// None when there is room.
pub(super) fn evictee(kept: &[Kept], parent: u32) -> Option<u32> {
    let oldest = |of: &mut dyn Iterator<Item = &Kept>| {
        of.min_by_key(|&&(_, _, order, thread)| (!thread, order)).map(|&(pid, ..)| pid)
    };
    if kept.iter().filter(|k| k.1 == parent).count() >= PER_PARENT {
        return oldest(&mut kept.iter().filter(|k| k.1 == parent));
    }
    if kept.len() >= TOTAL {
        return oldest(&mut kept.iter());
    }
    None
}
