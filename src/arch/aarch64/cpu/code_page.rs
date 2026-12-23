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

//! A frame about to be mapped executable for EL0, brought into step with
//! instruction fetch on every CPU.

use core::arch::asm;

use super::code_sync::{sync, Maintain};
use crate::arch::aarch64::mmu::pointer::ram_span;

struct ThisCpu;

impl Maintain for ThisCpu {
    fn clean(&mut self, line: u64) {
        // SAFETY: the line is one of a frame in the direct map; a clean writes
        // back what memory is to hold and changes no value.
        unsafe { asm!("dc cvau, {}", in(reg) line, options(nostack, preserves_flags)) };
    }
    fn invalidate(&mut self, line: u64) {
        // SAFETY: the line is one of a frame in the direct map; dropping it
        // from the instruction caches only makes the next fetch read memory.
        unsafe { asm!("ic ivau, {}", in(reg) line, options(nostack, preserves_flags)) };
    }
    fn invalidate_all(&mut self) {
        // SAFETY: instruction caches hold no data of their own; emptying them
        // on every CPU only makes later fetches read memory.
        unsafe { asm!("ic ialluis", options(nostack, preserves_flags)) };
    }
    fn complete(&mut self) {
        // SAFETY: the barrier waits for the maintenance before it and touches
        // neither memory nor a register.
        unsafe { asm!("dsb ish", options(nostack, preserves_flags)) };
    }
    fn refetch(&mut self) {
        // SAFETY: the barrier discards what this CPU fetched ahead, which it
        // fetches again; no state of the program changes.
        unsafe { asm!("isb", options(nostack, preserves_flags)) };
    }
}

/// `len` bytes of RAM at physical `pa` are what EL0 fetches once mapped. What
/// the direct map does not reach the kernel has not written.
pub fn sync_code(pa: u64, len: u64) {
    let Some(start) = ram_span(pa, len) else { return };
    let ctr: u64;
    // SAFETY: CTR_EL0 is readable at EL1 and changes nothing.
    unsafe { asm!("mrs {}, ctr_el0", out(reg) ctr, options(nomem, nostack, preserves_flags)) };
    sync(ctr, start as u64, len, &mut ThisCpu);
}
