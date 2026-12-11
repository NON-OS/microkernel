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

//! The domain calls of aarch64 backend (aarch64.rs), each to the backend
//! in service.

use crate::arch::aarch64::iommu::dart::backend as dart;
use crate::arch::aarch64::iommu::smmu::backend as smmu;
use crate::memory::addr::PhysAddr;
use crate::memory::iommu::{DeviceAddress, DomainId, IommuError, IommuProtection};

use super::on_smmu;

pub(in crate::memory::iommu) fn allocate_domain() -> Result<DomainId, IommuError> {
    if on_smmu() {
        smmu::allocate_domain()
    } else {
        dart::allocate_domain()
    }
}

pub(in crate::memory::iommu) fn free_domain(id: DomainId) -> Result<(), IommuError> {
    if on_smmu() {
        smmu::free_domain(id)
    } else {
        dart::free_domain(id)
    }
}

pub(in crate::memory::iommu) fn attach_device(
    id: DomainId,
    device: DeviceAddress,
) -> Result<(), IommuError> {
    if on_smmu() {
        smmu::attach_device(id, device)
    } else {
        dart::attach_device(id, device)
    }
}

pub(in crate::memory::iommu) fn detach_device(
    id: DomainId,
    device: DeviceAddress,
) -> Result<(), IommuError> {
    if on_smmu() {
        smmu::detach_device(id, device)
    } else {
        dart::detach_device(id, device)
    }
}

/// # Safety
///
/// As `IommuDomain::map`: the caller vouches the device may touch
/// `[phys, phys + size)` under `protection` until it is unmapped.
pub(in crate::memory::iommu) unsafe fn map(
    id: DomainId,
    iova: u64,
    phys: PhysAddr,
    size: usize,
    protection: IommuProtection,
) -> Result<(), IommuError> {
    // SAFETY: the contract of the caller, passed on unchanged.
    unsafe {
        if on_smmu() {
            smmu::map(id, iova, phys, size, protection)
        } else {
            dart::map(id, iova, phys, size, protection)
        }
    }
}

pub(in crate::memory::iommu) fn unmap(
    id: DomainId,
    iova: u64,
    size: usize,
) -> Result<(), IommuError> {
    if on_smmu() {
        smmu::unmap(id, iova, size)
    } else {
        dart::unmap(id, iova, size)
    }
}
