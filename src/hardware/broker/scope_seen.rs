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

//! What a scope row reads of a device (scope.rs).

use super::pin::Bdf;

/// The fields of a DeviceRecord a row reads.
pub(crate) struct Seen {
    pub bus: u8,
    pub vendor: u16,
    pub device: u16,
    pub class: u32,
    pub pci_class: u8,
    pub pci_sub: u8,
    pub progif: u8,
    /// Where a PCI function sits, from the kernel's own index; never in
    /// the record a capsule reads.
    pub at: Option<Bdf>,
}
