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

//! `rdmsr` and the unsafe `wrmsr`, each counting the access; the write
//! contract bars changes to paging, segment bases or syscall entry.

use super::msr_stats::{increment_reads, increment_writes};
use core::arch::asm;

#[inline]
pub fn rdmsr(msr: u32) -> u64 {
    increment_reads();
    let low: u32;
    let high: u32;
    // SAFETY: RDMSR at ring 0 changes no state. An MSR this CPU lacks raises
    // #GP, a fault and not undefined behaviour.
    unsafe {
        asm!(
            "rdmsr",
            in("ecx") msr,
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((high as u64) << 32) | (low as u64)
}

/// Writes `value` to MSR `msr`.
///
/// # Safety
/// Ring 0, `msr` exists on this CPU, and the write keeps what the kernel
/// relies on: no change to paging, segment bases, the syscall entry or the
/// memory type of memory the caller does not own.
#[inline]
pub unsafe fn wrmsr(msr: u32, value: u64) {
    increment_writes();
    let low = value as u32;
    let high = (value >> 32) as u32;
    // SAFETY: WRMSR at ring 0 of an MSR this CPU has (this fn contract);
    // what the new value means is the caller to answer for.
    unsafe {
        asm!(
            "wrmsr",
            in("ecx") msr,
            in("eax") low,
            in("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
}
