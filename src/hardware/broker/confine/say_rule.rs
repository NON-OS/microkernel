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
//! The tag a confinement line of the broker carries: the unit that confines
//! the device on this machine. AMD-Vi on a machine whose IVRS the kernel
//! took; VT-d otherwise, and on a machine with no unit, where the line says
//! why nothing confines it. Pure, so the host proofs hold it.

use crate::memory::iommu::IommuVendor;

pub(super) const fn tag(vendor: IommuVendor) -> &'static [u8] {
    match vendor {
        IommuVendor::AmdVi => b"[AMD-VI] ",
        _ => b"[VT-D] ",
    }
}
