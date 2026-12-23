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

//! IOAPIC register access: select and window reads and writes that work
//! only while the boot identity map is live, counting and refusing any
//! later access.

use core::sync::atomic::{AtomicU64, Ordering};

use super::constants::IOAPIC_WIN;
use super::state::IOAPIC_BASE;
use crate::arch::x86_64::interrupt::ioapic::reg_lock::locked;

/// Accesses refused because the identity map of the loader was gone: it is the
/// only mapping of IOAPIC_BASE, a physical address from the MADT, and this
/// driver programs the chip only from the init_core_systems of the boot, before it
/// goes. A later caller is a bug in this module and is counted, not run.
pub(super) static LATE_ACCESSES: AtomicU64 = AtomicU64::new(0);

/// The chip select and window registers, while they are mapped.
fn window() -> Option<(*mut u32, *mut u32)> {
    if !crate::arch::paging::boot_identity_live() {
        if LATE_ACCESSES.fetch_add(1, Ordering::Relaxed) == 0 {
            crate::sys::serial::println(b"[APIC] the interrupt router (I/O APIC) was used after its boot mapping went; that use was skipped");
        }
        debug_assert!(false, "boot I/O APIC access after the identity map went");
        return None;
    }
    let base = IOAPIC_BASE.load(Ordering::Relaxed);
    Some((base as *mut u32, (base + IOAPIC_WIN as u64) as *mut u32))
}

/// Read I/O APIC register `reg`; 0 once the chip is no longer mapped.
///
/// # Safety
/// `reg` names a register of the chip (ID, version, or a redirection half
/// below 2 * the chip entries past IOAPIC_REDTBL).
pub(super) unsafe fn ioapic_read(reg: u32) -> u32 {
    let Some((regsel, window)) = window() else { return 0 };
    /*
     * The same chip the broker programs: share its register lock so the
     * index and the window are never split by another CPU.
     */
    locked(|| {
        // SAFETY: both registers lie in the page of the chip, which the identity
        // map still maps (window), dword-aligned; the select-then-read pair
        // runs under the register lock of the chip.
        unsafe {
            core::ptr::write_volatile(regsel, reg);
            core::ptr::read_volatile(window)
        }
    })
}

/// Write I/O APIC register `reg`; dropped once the chip is no longer mapped.
///
/// # Safety
/// As `ioapic_read`, and a redirection write routes or masks a line where
/// the caller means it to.
pub(super) unsafe fn ioapic_write(reg: u32, value: u32) {
    let Some((regsel, window)) = window() else { return };
    locked(|| {
        // SAFETY: as in ioapic_read: the page of the chip, mapped and aligned,
        // under its register lock.
        unsafe {
            core::ptr::write_volatile(regsel, reg);
            core::ptr::write_volatile(window, value);
        }
    })
}
