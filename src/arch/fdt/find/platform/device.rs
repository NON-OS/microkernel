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

//! `PlatformDevice`, `PlatformIrq` and `IrqSource`: what the broker publishes for one
//! allowlisted device-tree node, with the window and device count limits.

use crate::arch::fdt::find::iommus::Iommus;
use crate::arch::fdt::node::DmaWindow;

use super::kind::PlatformKind;

/// Register windows kept per device; the Pi 4 have one or two.
pub const MAX_WINDOWS: usize = 4;
/// Platform devices kept from one tree.
pub const MAX_PLATFORM: usize = 8;

/// Where an interrupt enters its controller. The line of an AIC interrupt
/// follows from the counts the AIC reports, once it is up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IrqSource {
    Spi(u32),
    Aic { die: u32, number: u32 },
}

/// A shared interrupt and its trigger, as the tree states them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformIrq {
    pub source: IrqSource,
    pub edge: bool,
}

/// One allowlisted node: where its registers are, the interrupt it raises
/// and where its DMA lands, all in CPU terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformDevice {
    pub kind: PlatformKind,
    /// `(base, size)` CPU physical, in `reg` order.
    pub windows: [(u64, u64); MAX_WINDOWS],
    pub window_count: usize,
    /// `None` when its first interrupt is not a shared one of a GIC
    /// or an Apple AIC.
    pub irq: Option<PlatformIrq>,
    /// `None` when no bus between it and the root maps its DMA anywhere.
    pub dma: Option<DmaWindow>,
    /// `dma-coherent`: its DMA snoops the caches of the CPU.
    pub coherent: bool,
    /// Which IOMMU translates its DMA, as which streams.
    pub iommus: Iommus,
}

impl PlatformDevice {
    pub const EMPTY: Self = Self {
        kind: PlatformKind::Sdhci,
        windows: [(0, 0); MAX_WINDOWS],
        window_count: 0,
        irq: None,
        dma: None,
        coherent: false,
        iommus: Iommus::None,
    };
}
