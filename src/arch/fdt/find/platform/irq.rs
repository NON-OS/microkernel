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

//! `first_shared`: the first interrupt of a node when it is a GIC SPI or a
//! device interrupt of an Apple AIC, with its trigger; falling-edge or
//! low-level flags are refused.

use crate::arch::fdt::endian::be_u32;
use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::irq::{aic_irq, gic_intid};
use crate::arch::fdt::node::NodeRef;
use crate::arch::fdt::parser::Fdt;

use super::super::aic::NEEDLES as AIC;
use super::super::gic::NEEDLES as GIC;
use super::device::{IrqSource, PlatformIrq};

/// Flags cell triggers a GIC SPI can be: rising edge and active-high level.
/// The GIC binding allows no other for an SPI; falling or low is a tree
/// for some other controller and is refused, not configured as its opposite.
const EDGE_RISING: u32 = 1;
const LEVEL_HIGH: u32 = 4;

/// The first interrupt of the node when a device can raise it. A line to another
/// controller (the legacy ARMC of the Pi) is not one the broker can route, and a
/// PPI or an AIC FIQ is that of a CPU, not those of a device.
pub(super) fn first_shared(fdt: &Fdt, node: &NodeRef) -> Result<Option<PlatformIrq>, FdtError> {
    let Some(spec) = fdt.interrupt(node, 0)? else {
        return Ok(None);
    };
    if fdt.compatible_with(&spec.controller, AIC)?.is_some() {
        return Ok(aic_irq(spec.cells)?.map(|irq| PlatformIrq {
            source: IrqSource::Aic { die: irq.die, number: irq.number },
            edge: irq.edge,
        }));
    }
    if fdt.compatible_with(&spec.controller, GIC)?.is_none() {
        return Ok(None);
    }
    spi(spec.cells)
}

fn spi(cells: &[u8]) -> Result<Option<PlatformIrq>, FdtError> {
    let intid = gic_intid(cells)?;
    if intid < 32 {
        return Ok(None);
    }
    let edge = match be_u32(cells, 8)? & 0xf {
        EDGE_RISING => true,
        LEVEL_HIGH => false,
        _ => return Err(FdtError::BadCells),
    };
    Ok(Some(PlatformIrq { source: IrqSource::Spi(intid), edge }))
}
