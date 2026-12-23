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

//! Whether a function is a bridge of the chipset, read from its class word
//! through config space, and which buses of segment 0 are root buses, from
//! one walk of every bridge: what the DMA rule and the claim check leave
//! out (types/dma_root.rs). Only reads; the port pair reaches every bus of
//! segment 0 before any ECAM window is registered, and no other segment,
//! where no function is left this way.

use super::super::types::dma_root::{bridge_of_chipset, Roots};

/// Whether segment, bus and devfn name a type 0 chipset bridge.
pub fn chipset_bridge((segment, bus, devfn): (u16, u8, u8)) -> bool {
    if segment != 0 {
        return false;
    }
    let root = root_bus(bus);
    class_at(bus, devfn).is_some_and(|(c, s)| bridge_of_chipset(0, bus, c, s, root))
}

/// Whether `bus` of segment 0 is a root bus.
pub fn root_bus(bus: u8) -> bool {
    static ROOTS: spin::Once<Roots> = spin::Once::new();
    ROOTS.call_once(walk).root(bus)
}

#[cfg(target_arch = "x86_64")]
fn read(bus: u8, devfn: u8, offset: u8) -> u32 {
    crate::drivers::pci::config::read32_unchecked(bus, devfn >> 3, devfn & 7, offset)
}

#[cfg(target_arch = "x86_64")]
fn class_at(bus: u8, devfn: u8) -> Option<(u8, u8)> {
    let id = read(bus, devfn, 0x08);
    let header = (read(bus, devfn, 0x0C) >> 16) & 0x7F;
    (id != !0 && header == 0).then_some(((id >> 24) as u8, (id >> 16) as u8))
}

/// Every PCI-to-PCI bridge of segment 0, its bus range marked.
#[cfg(target_arch = "x86_64")]
fn walk() -> Roots {
    let mut roots = Roots::new();
    for bus in 0..=255u8 {
        for device in 0..32u8 {
            for function in 0..8u8 {
                let devfn = device << 3 | function;
                if read(bus, devfn, 0x00) & 0xFFFF == 0xFFFF {
                    if function == 0 {
                        break;
                    }
                    continue;
                }
                let header = read(bus, devfn, 0x0C) >> 16;
                if header & 0x7F == 1 {
                    let buses = read(bus, devfn, 0x18);
                    roots.cover((buses >> 8) as u8, (buses >> 16) as u8);
                }
                if function == 0 && header & 0x80 == 0 {
                    break;
                }
            }
        }
    }
    roots
}

#[cfg(not(target_arch = "x86_64"))]
fn class_at(_: u8, _: u8) -> Option<(u8, u8)> {
    None
}

#[cfg(not(target_arch = "x86_64"))]
fn walk() -> Roots {
    Roots::new()
}
