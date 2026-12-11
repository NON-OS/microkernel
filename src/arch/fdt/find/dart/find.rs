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

//! Every `apple,t8110-dart` node, each held to what the driver can program:
//! a register window, through the parents' `ranges`, that covers 256
//! streams; a nonzero `phandle` a device can name; and `#iommu-cells` of 1,
//! the stream of a device. A node that fails any of these, or repeats another
//! phandle, refuses the whole set: no DART is described from a tree that
//! describes one wrongly, and every device behind one stays without DMA.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::parser::Fdt;

use super::info::{DartInfo, Darts, WINDOW_MIN};

const T8110: &[&[u8]] = &[b"apple,t8110-dart"];

/// The tree DARTs, or the error that refuses them all.
pub fn find(fdt: &Fdt) -> Result<Darts, FdtError> {
    let mut darts = Darts::EMPTY;
    for found in fdt.devices(T8110) {
        let (node, _) = found?;
        let (base, size) = fdt.mmio(&node, 0)?.ok_or(FdtError::BadCells)?;
        if size < WINDOW_MIN {
            return Err(FdtError::BadCells);
        }
        let phandle = match fdt.property(&node, b"phandle")? {
            Some(p) if p.data.len() == 4 => p.u32()?,
            _ => return Err(FdtError::BadCells),
        };
        let cells = fdt.property(&node, b"#iommu-cells")?.map(|c| c.cell_count()).transpose()?;
        if phandle == 0 || cells != Some(1) || darts.by_phandle(phandle).is_some() {
            return Err(FdtError::BadCells);
        }
        let coherent = fdt.property(&node, b"dma-coherent")?.is_some();
        let slot = darts.units.get_mut(darts.count).ok_or(FdtError::BadCells)?;
        *slot = Some(DartInfo { base, size, phandle, coherent });
        darts.count += 1;
    }
    Ok(darts)
}
