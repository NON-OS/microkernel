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

//! Address space a guest gave back, offered first to its next mapping that
//! fits, as Linux's mmap takes a freed range again. The mapping cursor only
//! climbs, so a program that maps and unmaps the same size over and over
//! (Telegram, 3,500 blocks of 176 KiB at its start) spent fresh address
//! space on every block and left a hole below each, where Linux would have
//! placed the next block in the range just freed.

use core::cell::RefCell;

use super::map_reuse_table::Table;
use crate::linux::guest::{page_up, window_met, Guest, MMAP_BASE, MMAP_LIMIT};

struct Freed(RefCell<Table>);
// SAFETY: the serve loop is the only thread that answers a guest's calls.
unsafe impl Sync for Freed {}
static FREED: Freed = Freed(RefCell::new(Table::new()));

/// Process `pid` unmapped `[at, at + len)`; only the cursor's own range is
/// offered again, never a part of the heap or the stack.
pub fn freed(pid: u32, at: u64, len: u64) {
    if at < MMAP_BASE || at.saturating_add(len) > MMAP_LIMIT {
        return;
    }
    FREED.0.borrow_mut().freed(pid, at, page_up(len));
}

/// A freed span for a mapping of `len`, newest first, that nothing the guest
/// holds meets now and no device window does; what is left of it after the mapping stays offered.
pub fn take(guest: &Guest, len: u64) -> Option<(u64, u64)> {
    let met = |at, span| guest.overlaps(at, span) || window_met(at, span).is_some();
    FREED.0.borrow_mut().take(guest.pid, page_up(len), met)
}

/// Process `pid` has ended. Its spans were kept for as long as it lived and
/// went nowhere after, so every process the family ever ran left up to 64.
pub fn forget(pid: u32) {
    FREED.0.borrow_mut().forget(pid);
}
