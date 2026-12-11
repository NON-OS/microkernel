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
//! described behind a DART read wrongly.
//!
//! The windows of a DART node are named by its `instance` property: 16 bytes a
//! window, a fourcc stored byte-reversed, an index, and an 8-byte name. On
//! the M5 every DART has a DART window beside its power-state (`PSWR`)
//! windows, and some a DMA address filter (`DAPF`, which m1n1 dapf.c
//! takes as window 1 of `dart-mtp`) or an `SMMU` window. The DART window is
//! the one used. A node with several DART windows (USB, the video encoder,
//! ISP, ANE) has each described as a DART of its own, but none of its
//! mappers is taken, since the ADT does not say which instance a mapper
//! stream is on (docs/apple/dart.md); a node of several windows and no
//! `instance` is left out.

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
        let Some(windows) = dart_windows(node.prop("instance"), reg / stride)? else {
            darts.left_out += 1;
            continue;
        };
        let one = windows.count_ones() == 1;
        for window in (0..32).filter(|i| windows >> i & 1 == 1) {
            let (base, size) = lineage.reg(window).map_err(DartError::Adt)?;
            if size < WINDOW_MIN || base.checked_add(size).is_none() {
                return Err(DartError::Window);
            }
            let index = darts.count;
            let slot = darts.units.get_mut(index).ok_or(DartError::TooMany)?;
            *slot = Some(Dart { base, size });
            darts.count += 1;
            if one {
                mappers(&mut darts, node, index)?;
            }
        }
        // Several DART windows: each is described, but the ADT does not say
        // which one the stream of a mapper is on, so no mapper is taken.
        darts.left_out += usize::from(!one);
    }
    Ok(darts)
}

/// The windows of a DART node that are DARTs, one bit each; None to leave
/// a node of several windows and no `instance` out; or why its `instance`
/// is read wrongly.
fn dart_windows(instance: Option<&[u8]>, windows: usize) -> Result<Option<u32>, DartError> {
    let Some(inst) = instance else {
        return Ok((windows == 1).then_some(1));
    };
    if inst.len() != 16 * windows || windows > 32 {
        return Err(DartError::Instance);
    }
    let mask = inst
        .chunks_exact(16)
        .enumerate()
        .filter(|(_, e)| e[..4] == *b"TRAD")
        .fold(0u32, |m, (i, _)| m | 1 << i);
    if mask == 0 {
        return Err(DartError::Instance);
    }
    Ok(Some(mask))
}
