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

//! A platform device from the tree as the broker `Described` record: its
//! interface, windows, IRQ, DMA window, IOMMU streams and, for the Pi 4
//! eMMC2, its clock rate from the firmware.

use crate::arch::aarch64::firmware;
use crate::arch::aarch64::interrupt_controller::lines;
use crate::arch::fdt::find::iommus::Iommus;
use crate::arch::fdt::find::platform::{PlatformDevice, PlatformKind};
use crate::hardware::broker::described::{
    BusWindow, Described, DescribedIommus, DescribedIrqs, Interface,
};

/// GENET is described but not published: the broker has to stop a device
/// DMA when its capsule lets go, and there is no public specification of
/// its registers to write that stop from.
pub(super) fn described_from(p: &PlatformDevice) -> Option<Described> {
    let interface = match p.kind {
        PlatformKind::Sdhci => Interface::Sdhci,
        PlatformKind::Xhci => Interface::Xhci,
        PlatformKind::Ahci => Interface::Ahci,
        PlatformKind::GenetV5 => return None,
    };
    let dma = p.dma.map(|w| BusWindow { bus_base: w.bus_base, cpu_base: w.cpu_base, size: w.size });
    // The the eMMC2 of Pi 4 is the only SDHCI on the allowlist, and its clock is
    // the firmware to say.
    let clock_hz = match p.kind {
        PlatformKind::Sdhci => firmware::clock_rate(firmware::CLOCK_EMMC2).unwrap_or(0),
        _ => 0,
    };
    Some(Described {
        interface,
        windows: p.windows,
        window_count: p.window_count,
        clock_hz,
        irqs: DescribedIrqs(
            p.irqs.map(|irq| irq.and_then(|i| Some((lines::line_of(i.source)?, i.edge)))),
        ),
        dma,
        coherent: p.coherent,
        iommus: match p.iommus {
            Iommus::None => DescribedIommus::None,
            Iommus::Streams { entries, count } => DescribedIommus::Streams { entries, count },
            Iommus::Unreadable(why) => DescribedIommus::Unreadable(why),
        },
    })
}
