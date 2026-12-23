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

//! xAPIC register access: `mmio_r32` and `mmio_w32` at compile-time checked
//! offsets of the mapped LAPIC page; an access before the page is mapped
//! is dropped and counted in `UNMAPPED_ACCESSES`.

use crate::memory::addr::{PhysAddr, VirtAddr};
use core::sync::atomic::{AtomicU64, Ordering};

use super::error::{ApicError, ApicResult};
use super::state::MMIO_BASE;
use crate::memory::layout::PAGE_SIZE;

/// Register accesses refused because no LAPIC page was mapped yet: each
/// one is a caller on the xAPIC path ahead of `init_xapic` or
/// `adopt_bsp_state`, the bug that once wrote offset 0x300 of a null base.
pub static UNMAPPED_ACCESSES: AtomicU64 = AtomicU64::new(0);

#[inline(always)]
pub fn mmio_base() -> VirtAddr {
    VirtAddr::new((MMIO_BASE.load(Ordering::Acquire) as u64) & !(PAGE_SIZE as u64 - 1))
}

/// The register `OFF` of the LAPIC page of this cpu, or None, counted, when no
/// page is mapped. `OFF` is checked at compile time to lie in the page and
/// on a 16-byte boundary, as every xAPIC register does.
#[inline(always)]
fn register<const OFF: u32>() -> Option<u64> {
    const { assert!(OFF < PAGE_SIZE as u32 && OFF % 16 == 0) };
    let base = mmio_base().as_u64();
    if base == 0 {
        // Said once: a lost EOI or a false ICR read is otherwise silent.
        if UNMAPPED_ACCESSES.fetch_add(1, Ordering::Relaxed) == 0 {
            crate::sys::serial::println(b"[APIC] the interrupt controller was used before its registers were mapped; that use was skipped");
        }
        debug_assert!(false, "LAPIC access before its page was mapped");
        return None;
    }
    Some(base + OFF as u64)
}

/// Read LAPIC register `OFF`; 0 when no LAPIC page is mapped.
#[inline(always)]
pub fn mmio_r32<const OFF: u32>() -> u32 {
    let Some(at) = register::<OFF>() else { return 0 };
    // SAFETY: MMIO_BASE is nonzero only once init_xapic stored the page
    // map_apic_mmio mapped with device attributes, or adopt_bsp_state
    // (secondary-cpu start) the base of copied sys::apic, which memory init
    // already republished as its permanent UC kernel-half mapping
    // (memory/unified/init/run.rs, before the low identity map goes).
    // Neither page is unmapped. OFF is inside the page and 16-byte aligned
    // (checked at compile time), so the dword is mapped and aligned.
    unsafe { core::ptr::read_volatile(at as *const u32) }
}

/// Write LAPIC register `OFF`; dropped, and counted, when no LAPIC page is
/// mapped.
#[inline(always)]
pub fn mmio_w32<const OFF: u32>(val: u32) {
    let Some(at) = register::<OFF>() else { return };
    // SAFETY: as in mmio_r32: a mapped device page that stays mapped, and
    // an aligned register offset inside it.
    unsafe { core::ptr::write_volatile(at as *mut u32, val) }
}

pub unsafe fn map_apic_mmio(pa: PhysAddr) -> ApicResult<VirtAddr> {
    crate::memory::mmio::map_device_memory(pa, PAGE_SIZE).map_err(|_| ApicError::MmioMapFailed)
}
