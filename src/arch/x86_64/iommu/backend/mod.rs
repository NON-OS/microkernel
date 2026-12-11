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

//! The IOMMU vendor backend: selects VT-d or AMD-Vi and dispatches domain
//! allocation, map and unmap, device attach and detach, capabilities,
//! identity devices and fault blocking to it.

#[cfg(feature = "nonos-iommu-amdvi")]
mod amd_capabilities;
#[cfg(feature = "nonos-iommu-amdvi")]
mod amd_device;
#[cfg(feature = "nonos-iommu-amdvi")]
mod amd_domain;
mod capabilities;
mod device;
mod dispatch;
mod dispatch_device;
mod domain;
mod enforced;
mod fault_block;
mod identity;
mod mapping;
mod noted;
mod refuse;
mod requester;
mod route;
mod select;

pub(crate) use capabilities::capabilities;
pub(crate) use dispatch::{allocate_domain, free_domain, map, unmap};
pub(crate) use dispatch_device::{attach_device, detach_device, translates};
pub(crate) use fault_block::{block_faulted, note_fault};
pub(crate) use identity::identity_devices;
pub(crate) use select::select_vendor;
