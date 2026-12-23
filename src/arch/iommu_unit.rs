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

//! Whether the IOMMU a firmware description names is one in service, and
//! how the IOMMU contract names a stream on it.

/// True when `unit` (the handle of the description for it: an `iommus` phandle
/// on aarch64) is a unit this kernel brought up and drives.
pub(crate) fn iommu_unit_in_service(unit: u32) -> bool {
    #[cfg(target_arch = "aarch64")]
    return crate::arch::aarch64::iommu::smmu::in_service_phandle() == Some(unit)
        || crate::arch::aarch64::iommu::dart::backend::in_service(unit);
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = unit;
        false
    }
}

/// True when the domain of a device may span `unit` and others like it: a
/// DART in service, whose set walks one set of tables from several DARTs. An
/// SMMU domain is on one unit.
pub(crate) fn iommu_unit_shares_tables(unit: u32) -> bool {
    #[cfg(target_arch = "aarch64")]
    return crate::arch::aarch64::iommu::dart::backend::in_service(unit);
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = unit;
        false
    }
}

/// How the IOMMU contract names stream `sid` of `unit`: the stream of a DART is
/// its phandle and the stream, since each DART numbers its own from zero;
/// any other unit is the stream alone. None for a DART stream past 255.
pub(crate) fn iommu_stream(unit: u32, sid: u32) -> Option<crate::memory::iommu::DeviceAddress> {
    use crate::memory::iommu::DeviceAddress;
    #[cfg(target_arch = "aarch64")]
    if crate::arch::aarch64::iommu::dart::backend::in_service(unit) {
        return u8::try_from(sid).ok().map(|s| DeviceAddress::dart(unit, s));
    }
    let _ = unit;
    Some(DeviceAddress::stream(sid))
}
