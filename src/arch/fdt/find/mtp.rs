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

//! MTP, the keyboard and the coprocessor of the trackpad, as the Apple first stage
//! writes it into the tree of the kernel (nonos-apple-stage1 kernel_tree_mtp.rs):
//! an `apple,asc-mailbox-v4` node and an `apple,dockchannel-hid` node with
//! `config` and `data` windows and `apple,fifo-size`, both naming the same
//! DART and stream in `iommus`. An `apple,rtk-helper-asc4` node behind that
//! stream holds the ASC window the CPU of MTP is started through; the tree of
//! an older stage has none, and MTP is then described and cannot be started.
//! Read whole or not at all: one of each, the windows large enough for the
//! registers the drivers reach, the FIFO size in range, and one `iommus`
//! entry, the same on all.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::find::iommus::{iommus, Iommus};
use crate::arch::fdt::find::mtp_part::Part;
use crate::arch::fdt::node::NodeRef;
use crate::arch::fdt::parser::Fdt;

const MAILBOX: &[&[u8]] = &[b"apple,asc-mailbox-v4"];
const ASC: &[&[u8]] = &[b"apple,rtk-helper-asc4"];
const HID: &[&[u8]] = &[b"apple,dockchannel-hid"];
/// The bytes of each window the drivers reach (asc_mailbox.rs,
/// dockchannel.rs).
const MAILBOX_LEN: u64 = 0x840;
/// Where the mailbox lies in the ASC window (nonos-apple-stage1 adt_mtp.rs).
const MAILBOX_AT: u64 = 0x8000;
const CONFIG_LEN: u64 = 0x8;
const DATA_LEN: u64 = 0x30;
const FIFO_MAX: u32 = 0x1_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MtpInfo {
    /// The ASC window, the mailbox in it; None from an older stage.
    pub asc: Option<(u64, u64)>,
    pub mailbox: (u64, u64),
    pub config: (u64, u64),
    pub data: (u64, u64),
    pub fifo: u32,
    /// The DART phandle and the stream, from `iommus`.
    pub dart: u32,
    pub stream: u8,
}

/// The one enabled node of `needles`, None for none, refused for two.
fn only<'a>(fdt: &Fdt<'a>, needles: &[&[u8]]) -> Result<Option<NodeRef<'a>>, FdtError> {
    let mut found = None;
    for d in fdt.devices(needles) {
        if found.replace(d?.0).is_some() {
            return Err(FdtError::BadCells);
        }
    }
    Ok(found)
}

fn window(fdt: &Fdt, node: &NodeRef, i: usize, least: u64) -> Result<(u64, u64), FdtError> {
    fdt.mmio(node, i)?.filter(|w| w.1 >= least).ok_or(FdtError::BadCells)
}

fn stream(fdt: &Fdt, node: &NodeRef) -> Result<(u32, u8), FdtError> {
    match iommus(fdt, node)? {
        Iommus::Streams { entries: [(unit, sid), ..], count: 1 } => {
            Ok((unit, u8::try_from(sid).map_err(|_| FdtError::BadCells)?))
        }
        _ => Err(FdtError::BadCells),
    }
}

/// The ASC window, which must hold the mailbox where every ASC has it: a
/// register reached through it is then one of this coprocessor.
fn asc(fdt: &Fdt, mailbox: (u64, u64), dma: (u32, u8)) -> Result<Option<(u64, u64)>, FdtError> {
    let Some(node) = only(fdt, ASC)? else { return Ok(None) };
    let w = window(fdt, &node, 0, MAILBOX_AT + MAILBOX_LEN)?;
    let held = w.0.checked_add(MAILBOX_AT) == Some(mailbox.0) && w.0.checked_add(w.1).is_some();
    (held && stream(fdt, &node)? == dma).then_some(Some(w)).ok_or(FdtError::BadCells)
}

/// The device addresses the DART of MTP is meant to hand out, base and
/// length, from `nonos,dma-range` of the ASC node; None when the tree has none
/// or one out of form.
pub fn range(fdt: &Fdt) -> Option<(u64, u64)> {
    let node = only(fdt, ASC).ok()??;
    let told = fdt.property(&node, b"nonos,dma-range").ok()??;
    let bytes: &[u8; 16] = told.data.try_into().ok()?;
    let (base, len) = bytes.split_at(8);
    let (base, len) =
        (u64::from_be_bytes(base.try_into().ok()?), u64::from_be_bytes(len.try_into().ok()?));
    (len > 0 && base.checked_add(len).is_some()).then_some((base, len))
}

/// None when the tree has neither node; one alone or out of form is refused.
pub fn find(fdt: &Fdt) -> Result<Option<MtpInfo>, FdtError> {
    read(fdt, &mut Part::Nodes)
}

/// Where `find` stops; None for a tree it does not refuse.
pub fn refused_at(fdt: &Fdt) -> Option<Part> {
    let mut at = Part::Nodes;
    read(fdt, &mut at).err().map(|_| at)
}

fn read(fdt: &Fdt, at: &mut Part) -> Result<Option<MtpInfo>, FdtError> {
    let (mbox, hid) = match (only(fdt, MAILBOX)?, only(fdt, HID)?) {
        (None, None) if only(fdt, ASC)?.is_none() => return Ok(None),
        (Some(m), Some(h)) => (m, h),
        _ => return Err(FdtError::BadCells),
    };
    *at = Part::Mailbox;
    let mailbox = window(fdt, &mbox, 0, MAILBOX_LEN)?;
    *at = Part::Config;
    let config = window(fdt, &hid, 0, CONFIG_LEN)?;
    *at = Part::Data;
    let data = window(fdt, &hid, 1, DATA_LEN)?;
    *at = Part::Fifo;
    let fifo = fdt.property(&hid, b"apple,fifo-size")?.ok_or(FdtError::BadCells)?.u32()?;
    if fifo == 0 || fifo > FIFO_MAX {
        return Err(FdtError::BadCells);
    }
    *at = Part::Stream;
    let (dart, stream) = stream(fdt, &mbox)?;
    if self::stream(fdt, &hid)? != (dart, stream) {
        return Err(FdtError::BadCells);
    }
    *at = Part::Asc;
    let asc = asc(fdt, mailbox, (dart, stream))?;
    Ok(Some(MtpInfo { asc, mailbox, config, data, fifo, dart, stream }))
}
