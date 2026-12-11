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

//! The DARTs the stage read from the ADT (adt_dart.rs), as the kernel
//! tree describes them: `apple,t8110-dart` with its window, one
//! `#iommu-cells` (a device stream), and the phandle a device `iommus`
//! names it by. No `dma-coherent` is written: the ADT carries none, and
//! the kernel treats the table of a t8110 walk as coherent by the driver rule
//! (Linux apple-dart.c sets `coherent_walk` for every DART).
//!
//! A device the stage copies names its DART as `iommus = <&dart stream>`,
//! resolved from the ADT `iommu-parent` through the mappers. A device
//! whose mapper is not found, or sits on a DART left out, gets no
//! `iommus`: the caller leaves the device out, so no DMA master is ever
//! described without the DART in front of it.

use crate::adt_dart::{DartError, Darts, PHANDLE_BASE};
use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::{reg2, Name};

pub fn write(w: &mut FdtWriter<'_>, darts: &Darts) -> Result<(), FdtWriteError> {
    for (i, d) in darts.units[..darts.count].iter().flatten().enumerate() {
        w.begin_node(Name::new("dart", Some(d.base)).as_str())?;
        w.prop_strings("compatible", &["apple,t8110-dart"])?;
        w.prop_cells("reg", &reg2(d.base, d.size))?;
        w.prop_u32("#iommu-cells", 1)?;
        w.prop_u32("phandle", PHANDLE_BASE + i as u32)?;
        w.end_node()?;
    }
    Ok(())
}

/// The `iommus` cells for a device whose ADT `iommu-parent` is `parent`:
/// the kernel tree phandle of its DART and its stream. None when the
/// DARTs were refused or no kept mapper has that phandle.
// Called by the writer of each DMA device; the tree copies no such device until
// the kernel has a driver for it.
#[allow(dead_code)]
pub fn iommus(darts: &Result<Darts, DartError>, parent: u32) -> Option<[u32; 2]> {
    let (dart, stream) = darts.as_ref().ok()?.resolve(parent)?;
    let dart = u32::try_from(dart).ok()?;
    Some([PHANDLE_BASE.checked_add(dart)?, u32::from(stream)])
}

/// Write a device `iommus`, or refuse it with `None` (see `iommus`).
#[allow(dead_code)]
pub fn write_iommus(
    w: &mut FdtWriter<'_>,
    darts: &Result<Darts, DartError>,
    parent: u32,
) -> Result<Option<()>, FdtWriteError> {
    let Some(cells) = iommus(darts, parent) else { return Ok(None) };
    w.prop_cells("iommus", &cells)?;
    Ok(Some(()))
}
