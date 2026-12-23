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
//! DART and stream in `iommus`. Read whole or not at all: one of each, the
//! windows large enough for the registers the drivers reach, the FIFO
//! size in range, and one `iommus` entry, the same on both.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::find::iommus::{iommus, Iommus};
use crate::arch::fdt::node::NodeRef;
use crate::arch::fdt::parser::Fdt;

const MAILBOX: &[&[u8]] = &[b"apple,asc-mailbox-v4"];
const HID: &[&[u8]] = &[b"apple,dockchannel-hid"];
/// The bytes of each window the drivers reach (asc_mailbox.rs,
/// dockchannel.rs).
const MAILBOX_LEN: u64 = 0x840;
const CONFIG_LEN: u64 = 0x8;
const DATA_LEN: u64 = 0x30;
const FIFO_MAX: u32 = 0x1_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MtpInfo {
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

/// MTP, None when the tree has neither node, refused when it has one alone
/// or either out of form.
pub fn find(fdt: &Fdt) -> Result<Option<MtpInfo>, FdtError> {
    let (mbox, hid) = match (only(fdt, MAILBOX)?, only(fdt, HID)?) {
        (None, None) => return Ok(None),
        (Some(m), Some(h)) => (m, h),
        _ => return Err(FdtError::BadCells),
    };
    let mailbox = window(fdt, &mbox, 0, MAILBOX_LEN)?;
    let config = window(fdt, &hid, 0, CONFIG_LEN)?;
    let data = window(fdt, &hid, 1, DATA_LEN)?;
    let fifo = fdt.property(&hid, b"apple,fifo-size")?.ok_or(FdtError::BadCells)?.u32()?;
    if fifo == 0 || fifo > FIFO_MAX {
        return Err(FdtError::BadCells);
    }
    let (dart, stream) = stream(fdt, &mbox)?;
    if self::stream(fdt, &hid)? != (dart, stream) {
        return Err(FdtError::BadCells);
    }
    Ok(Some(MtpInfo { mailbox, config, data, fifo, dart, stream }))
}
