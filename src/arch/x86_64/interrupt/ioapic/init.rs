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

//! I/O APIC init: caches the MADT source overrides and NMIs, maps each
//! the register window of the chip uncached, reads its redirection count and
//! records the mapping in the memory audit; runs once.

use crate::memory::addr::PhysAddr;
use core::sync::atomic::Ordering;

use super::constants::*;
use super::error::{IoApicError, IoApicResult};
use super::mmio::{map_mmio, reg_read};
use super::state::*;
use super::types::{MadtIoApic, MadtIso, MadtNmi};
use crate::memory::layout::PAGE_SIZE;
use crate::memory::paging::types::PagePermissions;
use crate::memory::proof::{self, CapTag};

/// # Safety
/// Once, at boot, with `ioapics` the MADT I/O APIC entries: each base is
/// the register window of a chip.
pub unsafe fn init(ioapics: &[MadtIoApic], iso: &[MadtIso], nmis: &[MadtNmi]) -> IoApicResult<()> {
    // SAFETY: the contract of this fn: each base is the window of a chip, which
    // map_mmio maps uncached before any register is read or written there.
    unsafe {
        if INITIALIZED.swap(true, Ordering::SeqCst) {
            return Err(IoApicError::AlreadyInitialized);
        }

        {
            let mut cache = ISO.lock();
            cache.iso.extend_from_slice(iso);
            cache.nmis.extend_from_slice(nmis);
        }

        let mut chips = IOAPICS.lock();
        let mut n = 0usize;

        for desc in ioapics.iter().take(MAX_IOAPIC) {
            let va = map_mmio(PhysAddr::new(desc.phys_base))?;
            // `va` is the window map_mmio just made over this chip; this
            // block unsafe covers the contract of the reg_read.
            let ver = reg_read(va, IOAPICVER);
            let maxredir = ((ver >> 16) & 0xFF) + 1;

            chips[n] = Some(IoApicChip { gsi_base: desc.gsi_base, redirs: maxredir, mmio: va });
            n += 1;

            let audit_flags = (PagePermissions::READ
                | PagePermissions::WRITE
                | PagePermissions::GLOBAL
                | PagePermissions::NO_CACHE)
                .to_pte_flags();
            proof::audit_map(
                va.as_u64(),
                desc.phys_base,
                PAGE_SIZE as u64,
                audit_flags,
                CapTag::KERNEL,
            );

            crate::log::logger::log_info!(
                "[IOAPIC] interrupt router (I/O APIC) mapped: {} interrupt lines from line {}",
                maxredir,
                desc.gsi_base
            );
        }

        COUNT.store(n, Ordering::Release);

        {
            let mut va = VEC_ALLOC.lock();
            va.reserve(crate::arch::x86_64::interrupt::apic::VEC_TIMER);
            va.reserve(crate::arch::x86_64::interrupt::apic::VEC_THERMAL);
            va.reserve(crate::arch::x86_64::interrupt::apic::VEC_ERROR);
            // The IPI vectors sit inside the range of this pool. A device line
            // handed one would run the TLB shootdown or reschedule handler.
            {
                use crate::arch::x86_64::interrupt_controller as ic;
                for v in [
                    ic::IPI_TLB_SHOOTDOWN,
                    ic::IPI_RESCHEDULE,
                    ic::IPI_PANIC,
                    ic::IPI_STOP,
                    ic::IPI_CALL_FUNCTION,
                    ic::IPI_BARRIER,
                ] {
                    va.reserve(v);
                }
            }
            // Reserve the driver-broker IRQ pool. Vectors in this
            // range are handed out only by `MkIrqBind` and must not
            // collide with kernel-internal IO-APIC routes.
            for v in crate::arch::x86_64::interrupt::broker::BROKER_VEC_MIN
                ..=crate::arch::x86_64::interrupt::broker::BROKER_VEC_MAX
            {
                va.reserve(v);
            }
        }

        Ok(())
    }
}
