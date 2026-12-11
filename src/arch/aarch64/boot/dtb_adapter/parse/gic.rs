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

//! The interrupt controller the tree names: a GICv2 or GICv3 distributor with
//! its CPU interface or redistributor base, or else an Apple AIC.

use super::describe;
use crate::arch::aarch64::boot::info::BootInfo;
use crate::arch::aarch64::gic::GicVersion;
use crate::arch::fdt::find::aic;
use crate::arch::fdt::find::gic::{find, GicVersion as FdtGicVersion};
use crate::arch::fdt::Fdt;

/// The interrupt controller the tree names: a GIC, or else an Apple AIC. A
/// tree with neither is refused rather than met with that of virt.
pub(super) fn populate(fdt: &Fdt, info: &mut BootInfo) -> Result<(), &'static [u8]> {
    let Some(g) = find(fdt).map_err(describe)? else {
        return populate_aic(fdt, info);
    };
    info.gic_dist_base = g.dist_base;
    // The second `reg` entry is the CPU interface on GICv2 and the first
    // redistributor region on GICv3.
    if g.version == FdtGicVersion::V3 {
        info.gic_version = Some(GicVersion::V3);
        info.gic_redist_base = g.redist_or_cpu_base;
    } else {
        info.gic_version = Some(GicVersion::V2);
        info.gic_cpu_base = g.redist_or_cpu_base;
    }
    Ok(())
}

/// The AIC a tree with no GIC names, said as found. virt GIC addresses
/// the defaults hold are cleared: nothing of a GIC is there to map.
fn populate_aic(fdt: &Fdt, info: &mut BootInfo) -> Result<(), &'static [u8]> {
    let a = match aic::find(fdt) {
        Ok(Some(a)) => a,
        Ok(None) => return Err(b"the device tree names no GIC or AIC this kernel drives"),
        Err(e) => return Err(describe(e)),
    };
    let (event, event_size) = a.event.unwrap_or((0, 0));
    crate::sys::serial::Line::new()
        .str(b"[DT] Apple AIC")
        .dec(a.version.number())
        .str(b" core=")
        .hex(a.core.0)
        .str(b"+")
        .hex(a.core.1)
        .str(b" event=")
        .hex(event)
        .str(b"+")
        .hex(event_size)
        .str(b" interrupt-cells=")
        .dec(u64::from(a.interrupt_cells))
        .end();
    info.gic_version = None;
    info.gic_dist_base = 0;
    info.gic_redist_base = 0;
    info.gic_cpu_base = 0;
    info.aic = Some(a);
    Ok(())
}
