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

//! Attaching the stream of a device to a domain with a stage 1 STE over the
//! domain CD, and detaching it back to an aborting STE.

use crate::memory::iommu::{DeviceAddress, DomainId, IommuError};

use super::super::domain::slot;
use super::super::encode::ste;
use super::super::state::with;
use super::super::stream_rule::held_elsewhere;

/// Point the stream of the device at the CD of the domain. A device no stream of
/// this unit reaches answers `NoIommu`, so the broker leaves it on
/// physical addresses and counts it unconfined.
pub fn attach_device(domain: DomainId, device: DeviceAddress) -> Result<(), IommuError> {
    with(|smmu| {
        let sid = smmu.stream(device).ok_or(IommuError::NoIommu)?;
        let at = slot(domain).ok_or(IommuError::InvalidDomain)?;
        let mut d = smmu.domains[at].ok_or(IommuError::InvalidDomain)?;
        // A stream another domain holds is that domain until it leaves it.
        let live = smmu.domains.iter().enumerate();
        let held = live.filter_map(|(i, d)| d.as_ref().map(|d| (i, &d.streams[..d.count])));
        if held_elsewhere(held, at, sid) {
            return Err(IommuError::DeviceAttachFailed);
        }
        if !d.add(sid) {
            return Err(IommuError::DeviceAttachFailed);
        }
        smmu.strtab.level2(sid, &mut smmu.cmdq, smmu.regs)?;
        // Held from before its STE is written: if the unit does not confirm
        // the STE, freeing the domain still takes it back first.
        smmu.domains[at] = Some(d);
        smmu.strtab.write(sid, ste::stage1(d.cd), &mut smmu.cmdq, smmu.regs)
    })
}

/// Leave the device denied: its STE aborts, never bypasses. A domain that
/// does not hold the stream of the device changes nothing: the stream is
//those of / another domain, or no its (NKA-2026-081).
pub fn detach_device(domain: DomainId, device: DeviceAddress) -> Result<(), IommuError> {
    with(|smmu| {
        let sid = smmu.stream(device).ok_or(IommuError::NoIommu)?;
        let at = slot(domain).ok_or(IommuError::InvalidDomain)?;
        let mut d = smmu.domains[at].ok_or(IommuError::InvalidDomain)?;
        if !d.holds(sid) {
            return Ok(());
        }
        smmu.strtab.write(sid, ste::abort(), &mut smmu.cmdq, smmu.regs)?;
        d.remove(sid);
        smmu.domains[at] = Some(d);
        Ok(())
    })
}
