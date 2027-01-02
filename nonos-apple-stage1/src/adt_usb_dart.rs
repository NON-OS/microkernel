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

//! The DART in front of a USB-C port of the M5: two instances and the stream
//! the controller is on. adt_dart.rs takes no mapper of such a DART, since
//! the tree does not say which instance a stream is on. macOS 26.7.3 sets
//! both up alike for this one (docs/apple/dart-units.md), so here both are
//! given, and only for the two USB controllers.
//!
//! Every window and the stream have to be those known, or the port gets no
//! DMA. Only the tree is read, no register.

use crate::adt::{Adt, AdtError, Lineage, Node};
use crate::adt_usb_types::{NEXT_PORT, NODES};

/// The instances in front of port 0.
pub const UNITS: [(u64, u64); 2] = [(0x4_02f0_0000, 0xc000), (0x4_02f8_0000, 0xc000)];
/// The stream of the controller, on both.
pub const STREAM: u32 = 1;
/// Bytes of an `instance` entry, one for each window of a DART.
const INSTANCE: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbDartError {
    /// The controller names no mapper, or one no DART has.
    Mapper,
    /// Two mappers have the name, so the DART is not known.
    Shared,
    /// Not two DART windows first, and no other after them.
    Instance,
    Adt(AdtError),
    /// This instance is elsewhere or of another length.
    Window(usize),
    /// The mapper is on this stream.
    Stream(u32),
}

/// The instances of the DART of port `port`, each with the controller on
/// `STREAM`; None when the tree has no such controller.
pub fn find(adt: &Adt<'_>, port: usize) -> Option<Result<[(u64, u64); 2], UsbDartError>> {
    let drd = adt.path(NODES.get(port)?.1)?;
    Some(read(adt, &drd, port as u64 * NEXT_PORT))
}

fn read(adt: &Adt<'_>, drd: &Node<'_>, by: u64) -> Result<[(u64, u64); 2], UsbDartError> {
    let parent = drd.u32("iommu-parent").map_err(|_| UsbDartError::Mapper)?;
    let arm_io = Lineage::<4>::of(adt, "/arm-io").ok_or(UsbDartError::Mapper)?;
    let (dart, mapper) = behind(&arm_io.node(), parent)?;
    if !two_darts(dart.prop("instance").unwrap_or_default()) {
        return Err(UsbDartError::Instance);
    }
    let lineage = arm_io.below(dart).ok_or(UsbDartError::Adt(AdtError::BadValue))?;
    let units = UNITS.map(|(base, len)| (base + by, len));
    for (i, &known) in units.iter().enumerate() {
        if lineage.reg(i).map_err(UsbDartError::Adt)? != known {
            return Err(UsbDartError::Window(i));
        }
    }
    match mapper.u32("reg").map_err(UsbDartError::Adt)? {
        STREAM => Ok(units),
        other => Err(UsbDartError::Stream(other)),
    }
}

/// The one mapper under `arm_io` with this phandle, and its DART.
fn behind<'a>(arm_io: &Node<'a>, phandle: u32) -> Result<(Node<'a>, Node<'a>), UsbDartError> {
    let darts = arm_io.children().filter(|c| c.is_compatible("dart,t8110"));
    let mut named = darts.flat_map(|d| d.children().map(move |m| (d, m))).filter(|(_, m)| {
        m.is_compatible("iommu-mapper") && m.u32("AAPL,phandle").ok() == Some(phandle)
    });
    let one = named.next().ok_or(UsbDartError::Mapper)?;
    match named.next() {
        Some(_) => Err(UsbDartError::Shared),
        None => Ok(one),
    }
}

/// Whether an `instance` names windows 0 and 1, and those alone, as DARTs.
/// The fourcc of an entry is stored byte-reversed.
fn two_darts(instance: &[u8]) -> bool {
    let is_dart = |e: &[u8]| e.starts_with(b"TRAD");
    instance.len().is_multiple_of(INSTANCE)
        && instance.len() >= 2 * INSTANCE
        && instance.chunks_exact(INSTANCE).enumerate().all(|(i, e)| is_dart(e) == (i < 2))
}
