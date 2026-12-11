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

use crate::adt_dart::{Darts, PHANDLE_BASE};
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
