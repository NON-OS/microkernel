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

//! Which PCI bridges of the chipset the boot DMA rule leaves alone, and
//! which buses of segment 0 are root buses. A bus is a root bus when no
//! PCI-to-PCI bridge's secondary-to-subordinate range covers it: config
//! cycles reach a function behind a bridge only through that range, so a
//! function found on such a bus hangs off the root complex itself, which
//! a class code it reports cannot change. Pure, and proven on the host
//! (kernel_proofs::dma_handoff).

/// PCI base class 06h, bridges.
pub const CLASS_BRIDGE: u8 = 0x06;

/// Whether a function of `class` and `subclass` at `segment` and `bus`,
/// `root` saying whether its bus is a root bus, is a chipset bridge: a
/// host or ISA bridge (subclass 00h or 01h) on bus 0 of segment 0, or a
/// host bridge on another root bus of segment 0, as on a machine with a
/// root complex per socket. Either may have Bus Master fixed on and issues
/// no DMA of its own; it is left, whatever the record says of it.
pub const fn bridge_of_chipset(segment: u16, bus: u8, class: u8, subclass: u8, root: bool) -> bool {
    let chipset = (bus == 0 && subclass <= 1) || (root && subclass == 0);
    class == CLASS_BRIDGE && segment == 0 && chipset
}

/// The buses of one segment some bridge's range covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roots([u64; 4]);

impl Roots {
    /// No bridge seen: every bus a root bus.
    pub const fn new() -> Self {
        Self([0; 4])
    }

    /// Mark the buses a bridge forwards to. A bridge whose secondary bus is
    /// 0, or above its subordinate bus, is not configured and covers none.
    pub fn cover(&mut self, secondary: u8, subordinate: u8) {
        if secondary == 0 || subordinate < secondary {
            return;
        }
        for bus in secondary..=subordinate {
            self.0[bus as usize / 64] |= 1 << (bus % 64);
        }
    }

    /// Whether no bridge seen covers `bus`.
    pub const fn root(&self, bus: u8) -> bool {
        self.0[bus as usize / 64] & 1 << (bus % 64) == 0
    }
}

impl Default for Roots {
    fn default() -> Self {
        Self::new()
    }
}
