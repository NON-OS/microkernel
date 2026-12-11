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

//! The Apple DARTs a device tree describes: one per DMA master on Apple
//! silicon (docs/apple/dart.md), each a node `apple,t8110-dart` that a
//! device names in its `iommus` as `<&dart stream>`. No `dma-coherent` is
//! read: the table walk of a t8110 is coherent by the rule of the driver, as Linux
//! Apple DART driver sets `coherent_walk` for every DART it drives
//! (AsahiLinux/linux at 201be96, drivers/iommu/apple-dart.c) and m1n1
//! writes its tables with a store barrier alone (src/dart.c at 1c6e5d8).

/// DARTs kept from one tree. An Apple M5 Mac has 36 DART instances.
pub const MAX_DARTS: usize = 40;
/// The registers of 256 streams end here (the driver `regs::WINDOW_LEN`).
pub const WINDOW_MIN: u64 = 0x1800;

/// One DART the tree describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DartInfo {
    pub base: u64,
    pub size: u64,
    /// What a device `iommus` names it by; never zero.
    pub phandle: u32,
}

/// Every DART the tree describes, in tree order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Darts {
    pub units: [Option<DartInfo>; MAX_DARTS],
    pub count: usize,
}

impl Darts {
    pub const EMPTY: Self = Self { units: [None; MAX_DARTS], count: 0 };

    /// The DART a device `iommus` names by `phandle`, if the tree
    /// described it.
    pub fn by_phandle(&self, phandle: u32) -> Option<&DartInfo> {
        self.units[..self.count].iter().flatten().find(|d| d.phandle == phandle)
    }

    pub fn iter(&self) -> impl Iterator<Item = &DartInfo> {
        self.units[..self.count].iter().flatten()
    }
}
