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

//! `program_route_external`: programs a GSI with a broker-supplied vector,
//! claiming the GSI for a capsule first and releasing it if the write
//! fails; trigger and polarity come from `line_mode`.

use super::super::error::{IoApicError, IoApicResult};
use super::super::gsi_owners;
use super::super::ops_helpers::iso_flags_for;
use super::super::ops_msi::is_gsi_claimed;
use super::super::types::{IsoFlags, Rte};
use super::line_mode::line_mode;
use super::program_route::program_route;

// Program an IO-APIC redirection entry with a caller-supplied
// vector. The vector must be allocated by the caller (the driver
// broker manages its own pool over the reserved 0x60..=0x6F range);
// this helper does the GSI ownership CAS (Free -> Capsule), the
// RTE construction, and the MMIO write. Trigger and polarity come
// from `line_mode`: the description of the device when the caller has one,
// then the MADT override, else ISA edge/high below GSI 16 and PCI level/low
// above. The CAS rolls back
// if `program_route` fails so a partial MMIO failure cannot strand an
// owner bit.
pub fn program_route_external(
    gsi: u32,
    vector: u8,
    dest_apic_id: u32,
    described: Option<(bool, bool)>,
) -> IoApicResult<(Rte, Option<u16>)> {
    if is_gsi_claimed(gsi) {
        return Err(IoApicError::GsiClaimedForMsi);
    }
    gsi_owners::claim_for_capsule(gsi)?;
    let mut rte = Rte::fixed(vector, dest_apic_id);
    let iso = iso_flags_for(gsi)
        .map(|f| (f.contains(IsoFlags::TRIGGER_LEVEL), f.contains(IsoFlags::POLARITY_ACTIVE_LOW)));
    let mode = line_mode(gsi, iso, described);
    rte.level_trigger = mode.level;
    rte.active_low = mode.active_low;
    match program(gsi, rte) {
        Ok(irte) => Ok((rte, irte)),
        Err(e) => {
            let _ = gsi_owners::release_capsule(gsi);
            Err(e)
        }
    }
}

/// Under remapping the entry names a remapping entry, returned to be given
/// back; otherwise it is compatibility format.
fn program(gsi: u32, rte: Rte) -> IoApicResult<Option<u16>> {
    #[cfg(feature = "nonos-iommu-intremap")]
    if crate::arch::x86_64::iommu::remap::is_remapping() {
        return super::program_remapped::program_remapped(gsi, rte).map(Some);
    }
    #[cfg(feature = "nonos-iommu-amdvi")]
    if crate::arch::x86_64::iommu::amd_vi::intr::is_remapping() {
        return super::program_amd::program_amd(gsi, rte);
    }
    program_route(gsi, rte).map(|()| None)
}
