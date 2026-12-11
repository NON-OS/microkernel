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

//! The tables of the DART set in RAM: 16 KiB, aligned to 16 KiB, zeroed before
//! the DART can see them (a zero entry maps nothing), and scrubbed when
//! they go back, since a table names physical memory.

use crate::arch::aarch64::mmu::pointer::ram;
use crate::memory::phys::{alloc_contiguous, free_contiguous, AllocFlags};

use super::super::geometry::{ENTRIES, PAGE};
use super::super::table::Tables;

const FRAME: u64 = 4096;
/// 4 KiB frames in one table.
const FRAMES: usize = (PAGE / FRAME) as usize;

/// The kernel view of a table `alloc` handed out.
fn view(table: u64) -> Option<&'static mut [u64; ENTRIES]> {
    let at = ram::<[u64; ENTRIES]>(table)?;
    // SAFETY: `table` is a 16 KiB run of frames `alloc` took from the
    // allocator for the set alone, written only under the lock of the set, and
    // the direct map that reaches it lives as long as the kernel.
    Some(unsafe { &mut *at })
}

pub(super) struct Frames;

impl Tables for Frames {
    /// A run of seven frames holds one aligned run of four; the frames
    /// either side of it go straight back.
    fn alloc(&mut self) -> Option<u64> {
        let run = 2 * FRAMES - 1;
        let base = alloc_contiguous(run, AllocFlags::ZERO)?;
        let at = base.checked_add(PAGE - 1)? & !(PAGE - 1);
        let head = ((at - base) / FRAME) as usize;
        if head > 0 {
            let _ = free_contiguous(base, head);
        }
        if run - head - FRAMES > 0 {
            let _ = free_contiguous(at + PAGE, run - head - FRAMES);
        }
        if view(at).is_none() {
            let _ = free_contiguous(at, FRAMES);
            return None;
        }
        Some(at)
    }

    fn read(&self, table: u64, index: usize) -> u64 {
        view(table).map_or(0, |t| t[index])
    }

    fn write(&mut self, table: u64, index: usize, entry: u64) {
        if let Some(t) = view(table) {
            t[index] = entry;
        }
    }

    fn free(&mut self, table: u64) {
        if let Some(t) = view(table) {
            t.fill(0);
        }
        let _ = free_contiguous(table, FRAMES);
    }
}
