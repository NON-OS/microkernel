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

//! `program_route`: writes the redirection entry of a GSI when compatibility
//! format is allowed, after moving the destination to a CPU the 8-bit
//! field can reach, and records the route in the memory audit.

use super::super::error::{IoApicError, IoApicResult};
use super::super::mmio::redtbl_write;
use super::super::ops_helpers::locate;
use super::super::types::Rte;
use crate::memory::proof::{self, CapTag};

pub fn program_route(gsi: u32, rte: Rte) -> IoApicResult<()> {
    super::compat::compat_allowed()?;
    write_route(gsi, rte)
}

/// The entry as `rte` has it, unchecked: for a caller that has made it a
/// remapping entry first (program_amd).
pub(super) fn write_route(gsi: u32, mut rte: Rte) -> IoApicResult<()> {
    let (chip, idx) = locate(gsi).ok_or(IoApicError::GsiNotFound)?;
    // The destination of the entry is 8 bits; an id past it goes to a CPU that fits.
    rte.dest_apic_id = crate::arch::x86_64::interrupt::apic::device_irq_dest(rte.dest_apic_id)
        .ok_or(IoApicError::NoReachableCpu)?;
    let (low, high) = rte.to_u32s();
    // SAFETY: chip.mmio is the window init mapped over this chip for the life of the kernel, and
    // locate keeps idx below its redirection count.
    unsafe {
        redtbl_write(chip.mmio, idx, low, high);
    }
    proof::audit_phys_alloc(
        ((gsi as u64) << 32) | rte.vector as u64,
        ((rte.dest_apic_id as u64) << 32) | rte.flags_bits() as u64,
        CapTag::KERNEL,
    );
    Ok(())
}
