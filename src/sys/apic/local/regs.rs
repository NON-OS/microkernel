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

//! Local APIC register access: `lapic_read_raw` and its write counterpart
//! go through the MMIO page in xAPIC mode or the matching MSR in x2APIC
//! mode, ignoring offsets not shaped as registers.

use core::sync::atomic::Ordering;

use super::shape::shaped;
use super::state::LAPIC_BASE;
use super::x2apic;

/// Read local APIC register `reg`; 0 for an offset not shaped as one.
///
/// LAPIC_BASE is always a mapping of the register page: it starts at the
/// architectural 0xFEE00000, which the identity map of the loader covers, and
/// memory init republishes it as its UC kernel-half mapping before that map
/// goes (memory/unified/init/run.rs). In x2APIC mode the window is gone and
/// the access is the equivalent MSR.
///
/// # Safety
/// `reg` names a register readable in the mode the APIC runs in: a read of
/// a write-only or absent x2APIC register is a #GP.
pub(in crate::sys::apic) unsafe fn lapic_read_raw(reg: u32) -> u32 {
    if !shaped(reg) {
        return 0;
    }
    if x2apic::is_x2(Ordering::Relaxed) {
        // SAFETY: a readable register (the contract of this function) in x2APIC
        // mode, shaped as checked above.
        return unsafe { x2apic::read(reg) };
    }
    // SAFETY: LAPIC_BASE maps the register page (above), and a shaped
    // offset is a 4-byte-aligned dword inside it.
    unsafe {
        let base = LAPIC_BASE.load(Ordering::Relaxed);
        let ptr = (base + reg as u64) as *const u32;
        core::ptr::read_volatile(ptr)
    }
}

/// Write local APIC register `reg`; an offset not shaped as one is dropped.
///
/// # Safety
/// `reg` names a register writable in the current mode, and `value` is one
/// the caller means the APIC to act on now: an ICR write sends an
/// interrupt, an EOI ends the one in service.
pub(in crate::sys::apic) unsafe fn lapic_write_raw(reg: u32, value: u32) {
    if !shaped(reg) {
        return;
    }
    if x2apic::is_x2(Ordering::Relaxed) {
        // SAFETY: a writable register (this function contract), shaped.
        unsafe { x2apic::write(reg, value) };
        return;
    }
    // SAFETY: LAPIC_BASE maps the register page, and a shaped offset is a
    // 4-byte-aligned dword inside it.
    unsafe {
        let base = LAPIC_BASE.load(Ordering::Relaxed);
        let ptr = (base + reg as u64) as *mut u32;
        core::ptr::write_volatile(ptr, value);
    }
}
