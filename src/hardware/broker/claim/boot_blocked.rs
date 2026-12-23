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

//! A claim refused for a PCI function the boot DMA pass blocked
//! (arch/x86_64/dma_pass): it stays out of every domain for the boot, so
//! no capsule's claim moves it into one.

use crate::hardware::broker::pci_index;

pub(super) fn boot_blocked(device_id: u64) -> bool {
    let Some(h) = pci_index::lookup(device_id) else { return false };
    let a = h.address;
    let key = (a.segment, a.bus, (a.device << 3) | (a.function & 7));
    #[cfg(target_arch = "x86_64")]
    return crate::arch::x86_64::dma_pass::kept::blocked(key);
    #[cfg(not(target_arch = "x86_64"))]
    return {
        let _ = key;
        false
    };
}
