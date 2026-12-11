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

//! The ADT DARTs and their mappers, as m1n1 reads them (src/dart.c and
//! proxyclient/m1n1/adt.py, AsahiLinux/m1n1 at 1c6e5d8; none of its code is
//! used). A DART is a node `/arm-io/dart-<name>` compatible `dart,t8110`
//! with one `reg` window per hardware instance and a `vm-base` of four or
//! eight bytes. Its mappers are children compatible `iommu-mapper`, each
//! with an `AAPL,phandle` and a `reg` that is the stream of a device on that
//! DART; a device names its mapper by that phandle in `iommu-parent`.
//!
//! Nothing here is trusted: every window is translated through the
//! ancestors' `ranges` and must land inside them, every stream is below
//! 256, every window holds 256 streams' registers, and a mapper phandle
//! names one mapper only. A DART or mapper that
//! breaks any of these refuses the whole set, so no device is ever
//! described behind a DART read wrongly. A DART of several windows is left
//! out: the ADT does not say which window serves which device.

use crate::adt::{Adt, AdtError, Lineage, Node};
pub use crate::adt_dart_types::*;

fn mappers(darts: &mut Darts, dart: Node<'_>, index: usize) -> Result<(), DartError> {
    for m in dart.children().filter(|c| c.is_compatible("iommu-mapper")) {
        let phandle = m.u32("AAPL,phandle").map_err(|_| DartError::Mapper)?;
        let stream = m.u32("reg").map_err(|_| DartError::Mapper)?;
        if stream >= STREAMS || phandle == 0 || darts.resolve(phandle).is_some() {
            return Err(DartError::Mapper);
        }
        let slot = darts.mappers.get_mut(darts.mapper_count).ok_or(DartError::TooMany)?;
        *slot = Some(Mapper { phandle, dart: index, stream: stream as u8 });
        darts.mapper_count += 1;
    }
    Ok(())
}

/// Every DART under `/arm-io`, or why none is taken.
pub fn find(adt: &Adt<'_>) -> Result<Darts, DartError> {
    let mut darts = Darts::EMPTY;
    let Some(arm_io) = adt.path("/arm-io") else { return Ok(darts) };
    for node in arm_io.children().filter(|c| c.is_compatible("dart,t8110")) {
        let mut path = [0u8; 64];
        let name = node.name();
        let len = 8 + name.len();
        let at = path.get_mut(..len).ok_or(DartError::Adt(AdtError::BadValue))?;
        at[..8].copy_from_slice(b"/arm-io/");
        at[8..].copy_from_slice(name);
        let path = core::str::from_utf8(at).map_err(|_| DartError::Adt(AdtError::BadValue))?;
        let lineage = Lineage::<4>::of(adt, path).ok_or(DartError::Adt(AdtError::BadValue))?;
        if !matches!(node.prop("vm-base").map(<[u8]>::len), None | Some(4) | Some(8)) {
            return Err(DartError::VmBase);
        }
        let (ac, sc) = arm_io.cells();
        let stride = (ac + sc) * 4;
        let reg = node.prop("reg").map_or(0, <[u8]>::len);
        if stride == 0 || reg == 0 || reg % stride != 0 {
            return Err(DartError::Adt(AdtError::BadValue));
        }
        // Every window must translate, whether or not the DART is kept.
        for i in 0..reg / stride {
            lineage.reg(i).map_err(DartError::Adt)?;
        }
        if reg / stride > 1 {
            darts.left_out += 1;
            continue;
        }
        let (base, size) = lineage.reg(0).map_err(DartError::Adt)?;
        if size < WINDOW_MIN {
            return Err(DartError::Window);
        }
        let index = darts.count;
        let slot = darts.units.get_mut(index).ok_or(DartError::TooMany)?;
        *slot = Some(Dart { base, size });
        darts.count += 1;
        mappers(&mut darts, node, index)?;
    }
    Ok(darts)
}
