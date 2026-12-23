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

//! The write window of a build that keeps page-table frames read-only. One
//! table word is written with interrupts off and CR0.WP clear on this CPU,
//! and CR0 and the interrupt flag are put back as they were straight after.
//! No asm here is `nomem`, so the store stays between the two CR0 writes.

use super::constants::CR0_WP;

/// RFLAGS.IF.
const IF: u64 = 1 << 9;

/// CR0 inside the window: write protection clear, every other bit kept.
pub const fn opened(cr0: u64) -> u64 {
    cr0 & !CR0_WP
}

/// Whether the window turns interrupts back on as it closes.
pub const fn reenables(rflags: u64) -> bool {
    rflags & IF != 0
}

/// Set `slot` to `value` inside the window.
#[cfg(feature = "nonos-ro-page-tables")]
#[inline]
pub fn write(slot: &mut u64, value: u64) {
    use core::arch::asm;
    let (rflags, cr0): (u64, u64);
    // SAFETY: ring 0. Interrupts are off before CR0 changes, so nothing else
    // runs on this CPU with WP clear; the store is the only memory access in
    // the window, and CR0 and IF are restored to the values read here.
    unsafe {
        asm!("pushfq", "pop {f}", "cli", "mov {c}, cr0", f = out(reg) rflags, c = out(reg) cr0);
        asm!("mov cr0, {}", in(reg) opened(cr0), options(nostack));
        core::ptr::write_volatile(slot, value);
        asm!("mov cr0, {}", in(reg) cr0, options(nostack));
        if reenables(rflags) {
            asm!("sti", options(nostack));
        }
    }
}

/// Set every word of `table` to `value` inside one window.
#[cfg(feature = "nonos-ro-page-tables")]
pub fn write_all(table: &mut [u64; 512], value: u64) {
    use core::arch::asm;
    let (rflags, cr0): (u64, u64);
    // SAFETY: as for `write`: interrupts are off before CR0 changes, the
    // stores are the only memory accesses in the window, and CR0 and IF are
    // restored to the values read here.
    unsafe {
        asm!("pushfq", "pop {f}", "cli", "mov {c}, cr0", f = out(reg) rflags, c = out(reg) cr0);
        asm!("mov cr0, {}", in(reg) opened(cr0), options(nostack));
        for slot in table.iter_mut() {
            core::ptr::write_volatile(slot, value);
        }
        asm!("mov cr0, {}", in(reg) cr0, options(nostack));
        if reenables(rflags) {
            asm!("sti", options(nostack));
        }
    }
}
