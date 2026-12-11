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

//! the IOMMU backend of aarch64: the SMMUv3 when the SMMU of the tree is in service,
//! else the DARTs of Apple when any is, else neither. Bring-up chooses once,
//! before any domain exists (report_dma_posture.rs), so every domain id
//! belongs to the backend that made it.

use crate::arch::aarch64::iommu::dart::backend as dart;
use crate::arch::aarch64::iommu::smmu::backend as smmu;
use crate::memory::iommu::{DeviceAddress, IommuCapabilities, IommuVendor};

pub(super) fn on_smmu() -> bool {
    smmu::select_vendor() == IommuVendor::ArmSmmuV3
}

pub(in crate::memory::iommu) fn select_vendor() -> IommuVendor {
    if on_smmu() {
        IommuVendor::ArmSmmuV3
    } else {
        dart::select_vendor()
    }
}

pub(in crate::memory::iommu) fn capabilities() -> IommuCapabilities {
    if on_smmu() {
        smmu::capabilities()
    } else {
        dart::capabilities()
    }
}

pub(in crate::memory::iommu) fn translates(device: DeviceAddress) -> bool {
    if on_smmu() {
        smmu::translates(device)
    } else {
        dart::translates(device)
    }
}

pub(in crate::memory::iommu) fn identity_devices() -> usize {
    if on_smmu() {
        smmu::identity_devices()
    } else {
        dart::identity_devices()
    }
}

// The domain calls, beside this file so each stays in bounds.
#[path = "aarch64_domain.rs"]
mod domain_calls;

pub(in crate::memory::iommu) use domain_calls::{
    allocate_domain, attach_device, detach_device, free_domain, map, unmap,
};
