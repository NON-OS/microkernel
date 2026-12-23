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

//! Whether a function is a host or ISA bridge of the chipset, read from its
//! class word through config space: what the DMA rule and the claim check
//! leave out (types/dma_plan.rs). Only reads; the port pair reaches bus 0
//! of segment 0 before any ECAM window is registered.

use super::super::types::dma_plan::bridge_of_chipset;

/// Whether segment, bus and devfn name a type 0 chipset bridge.
pub fn chipset_bridge((segment, bus, devfn): (u16, u8, u8)) -> bool {
    if segment != 0 || bus != 0 {
        return false;
    }
    class_at(devfn).is_some_and(|(class, subclass)| bridge_of_chipset(0, 0, class, subclass))
}

#[cfg(target_arch = "x86_64")]
fn class_at(devfn: u8) -> Option<(u8, u8)> {
    use crate::drivers::pci::config::read32_unchecked;
    let (d, f) = (devfn >> 3, devfn & 7);
    let id = read32_unchecked(0, d, f, 0x08);
    let header = (read32_unchecked(0, d, f, 0x0C) >> 16) & 0x7F;
    (id != !0 && header == 0).then_some(((id >> 24) as u8, (id >> 16) as u8))
}

#[cfg(not(target_arch = "x86_64"))]
fn class_at(_: u8) -> Option<(u8, u8)> {
    None
}
