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

//! MTP and its DockChannel (adt_mtp.rs) in the tree of the kernel, in the shape
//! of the bindings of Asahi Linux (at 201be96): the ASC mailbox
//! (`apple,asc-mailbox-v4`), the ASC its CPU is started through
//! (`apple,rtk-helper-asc4`, `asc`; at 8488d50bbc52) and the HID transport FIFOs
//! (`apple,dockchannel-hid`, `config` and `data`, `apple,fifo-size`). All
//! carry the `iommus` of the mapper of MTP. When that does not resolve to a DART
//! the stage kept, no node is written: the DMA of MTP goes through its DART
//! or MTP is not described. `nonos,dma-range` on the ASC is the range of device
//! addresses that DART is meant for, base and length (adt_mtp_range.rs).
//! The ADT names no SRAM of MTP. It is written as the second window of the
//! ASC, `sram`, from the tree of Asahi Linux for this chip, and only where the
//! ASC lies as it does there.

use crate::adt_dart::{DartError, Darts};
use crate::adt_mtp::Mtp;
use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::{reg2, Name};
use crate::kernel_tree_dart::iommus;

/// The ASC of MTP and its SRAM on the M5 (t8142.dtsi, AsahiLinux/linux at
/// 7ca6b7fb9274).
const M5_ASC: u64 = 0x3_9460_0000;
const M5_SRAM: (u64, u64) = (0x3_946c_0000, 0x10_0000);

/// Say that the ADT has an MTP the kernel is not handed, and why: 1 for one
/// read wrongly, 2 for one whose DART the stage did not keep. Said nowhere,
/// the keyboard would be missing with no word of it.
pub fn left_out(w: &mut FdtWriter<'_>, why: u32) -> Result<(), FdtWriteError> {
    w.begin_node("mtp-left-out")?;
    w.prop_strings("compatible", &["nonos,mtp-left-out"])?;
    w.prop_u32("nonos,why", why)?;
    w.end_node()
}

/// Whether the nodes were written.
pub fn write(
    w: &mut FdtWriter<'_>,
    mtp: &Mtp,
    range: Option<(u64, u64)>,
    darts: &Result<Darts, DartError>,
) -> Result<bool, FdtWriteError> {
    let Some(dma) = iommus(darts, mtp.iommu_parent) else { return Ok(false) };
    w.begin_node(Name::new("mtp", Some(mtp.asc.0)).as_str())?;
    w.prop_strings("compatible", &["apple,rtk-helper-asc4"])?;
    let (a, s) = (reg2(mtp.asc.0, mtp.asc.1), reg2(M5_SRAM.0, M5_SRAM.1));
    let windows = if mtp.asc.0 == M5_ASC { 2 } else { 1 };
    w.prop_cells("reg", &[a, s].as_flattened()[..4 * windows])?;
    w.prop_strings("reg-names", &["asc", "sram"][..windows])?;
    w.prop_cells("iommus", &dma)?;
    if let Some((base, len)) = range {
        w.prop_cells("nonos,dma-range", &reg2(base, len))?;
    }
    w.end_node()?;
    let (base, len) = mtp.mailbox;
    w.begin_node(Name::new("mailbox", Some(base)).as_str())?;
    w.prop_strings("compatible", &["apple,asc-mailbox-v4"])?;
    w.prop_cells("reg", &reg2(base, len))?;
    w.prop_cells("iommus", &dma)?;
    w.end_node()?;
    let (c, d) = (reg2(mtp.config.0, mtp.config.1), reg2(mtp.data.0, mtp.data.1));
    w.begin_node(Name::new("input", Some(mtp.config.0)).as_str())?;
    w.prop_strings("compatible", &["apple,dockchannel-hid"])?;
    w.prop_cells("reg", &[c[0], c[1], c[2], c[3], d[0], d[1], d[2], d[3]])?;
    w.prop_strings("reg-names", &["config", "data"])?;
    w.prop_u32("apple,fifo-size", mtp.fifo)?;
    w.prop_cells("iommus", &dma)?;
    w.end_node()?;
    Ok(true)
}
