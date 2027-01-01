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

//! The DART set under the names `memory::iommu` calls (set.rs): domain ids
//! are slots plus one, as the SMMU are, and a device is a DART phandle
//! and its stream.

use crate::memory::addr::PhysAddr;
use crate::memory::iommu::{DeviceAddress, DomainId, IommuError, IommuProtection};

use super::super::pte::Access;
use super::super::set::{SetError, MAX_DOMAINS};
use super::super::table::MapError;
use super::super::unit::DartError;
use super::frames::Frames;
use super::state::with;

fn slot(id: DomainId) -> Result<usize, IommuError> {
    let raw = usize::from(id.as_u16());
    (1..=MAX_DOMAINS).contains(&raw).then(|| raw - 1).ok_or(IommuError::InvalidDomain)
}

fn device(d: DeviceAddress) -> Result<(u32, u8), IommuError> {
    match d {
        DeviceAddress::Dart { unit, stream } => Ok((unit, stream)),
        DeviceAddress::Pci { .. } | DeviceAddress::Stream(_) => Err(IommuError::NoIommu),
    }
}

fn error(e: SetError) -> IommuError {
    match e {
        SetError::Exhausted => IommuError::DomainExhausted,
        SetError::NoDomain => IommuError::InvalidDomain,
        SetError::NoUnit => IommuError::NoIommu,
        SetError::OtherUnit | SetError::Held => IommuError::DeviceAttachFailed,
        SetError::Unbound => IommuError::NotInitialized,
        SetError::Unaligned | SetError::Map(MapError::Unaligned) => IommuError::InvalidSize,
        SetError::NotMapped => IommuError::NotMapped,
        SetError::Stranded => IommuError::Stranded,
        SetError::NoMemory | SetError::Map(MapError::NoMemory) => IommuError::PageTableExhausted,
        SetError::Map(MapError::Mapped) => IommuError::AlreadyMapped,
        SetError::Map(MapError::OutOfRange | MapError::Unmappable) => IommuError::InvalidIova,
        SetError::Dart(DartError::NoStream(_)) => IommuError::InvalidDevice,
        SetError::Failed | SetError::Dart(_) => IommuError::BackendFault,
    }
}

pub fn allocate_domain() -> Result<DomainId, IommuError> {
    with(|s| s.allocate().map(|at| DomainId::new(at as u16 + 1)).map_err(error))
}

/// Its streams off, then its tables back; a stream that will not go off
/// keeps the domain and its tables.
pub fn free_domain(domain: DomainId) -> Result<(), IommuError> {
    with(|s| s.free(slot(domain)?, &mut Frames).map_err(error))
}

pub fn attach_device(domain: DomainId, d: DeviceAddress) -> Result<(), IommuError> {
    let (unit, sid) = device(d)?;
    with(|s| {
        let taken = s.left(unit).is_some();
        let answer = s.attach(slot(domain)?, unit, sid, &mut Frames).map_err(error);
        if let Some(left) = s.left(unit).filter(|_| !taken) {
            super::left::say(unit, left);
        }
        answer
    })
}

pub fn detach_device(domain: DomainId, d: DeviceAddress) -> Result<(), IommuError> {
    let (unit, sid) = device(d)?;
    with(|s| s.detach(slot(domain)?, unit, sid).map_err(|_| IommuError::DeviceDetachFailed))
}

/// # Safety
///
/// As `IommuDomain::map`: the caller vouches the device may touch
/// `[phys, phys + size)` under `protection` until it is unmapped.
pub unsafe fn map(
    domain: DomainId,
    iova: u64,
    phys: PhysAddr,
    size: usize,
    protection: IommuProtection,
) -> Result<(), IommuError> {
    let access =
        Access { read: protection.read, write: protection.write, cached: !protection.mmio };
    let range = (iova, phys.as_u64(), size as u64);
    with(|s| s.map(slot(domain)?, range, access, &mut Frames).map_err(error))
}

/// `Ok` only once the TLB of no stream holds any of the range.
pub fn unmap(domain: DomainId, iova: u64, size: usize) -> Result<(), IommuError> {
    with(|s| s.unmap(slot(domain)?, iova, size as u64, &mut Frames).map_err(error))
}
