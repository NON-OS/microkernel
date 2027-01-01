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

//! MTP, the coprocessor in front of the keyboard and trackpad, and the
//! DockChannel it speaks HID over, as the ADT of the M5 gives them
//! (docs/apple/input.md).
//!
//! - `/arm-io/mtp` (`iop,ascwrap-v6`): the ASC; its mailbox is 0x8000 into
//!   the first window, as m1n1 takes an ASC (src/asc.c at 1c6e5d8). The whole
//!   window is handed over: the register that starts its CPU lies in it.
//! - `/arm-io/dockchannel-mtp` (`dockchannel,t8002`): six windows. Their
//!   offsets in the block match the t8112 tree of Asahi Linux (at 201be96):
//!   0x14000 the interrupt registers, 0x30000 config, 0x34000 data,
//!   0x28000 and 0x2c000 the side of the coprocessor. A node whose windows do not
//!   lie at those offsets is refused, not guessed at.
//! - Both name their DMA as `iommu-parent`; MTP and the transport under the
//!   DockChannel must name the same mapper.

use crate::adt::{Adt, AdtError, Lineage};

/// The ASC mailbox offset in the ASC window, and the registers' extent.
const MAILBOX_AT: u64 = 0x8000;
const MAILBOX_LEN: u64 = 0x4000;
/// Window offsets from the first window of the DockChannel block.
const WINDOWS: [u64; 6] = [0, 0x14000, 0x30000, 0x34000, 0x28000, 0x2c000];
const CONFIG: usize = 2;
const DATA: usize = 3;
/// Bytes of config and data the driver reaches (dockchannel.rs).
const CONFIG_LEN: u64 = 0x8;
const DATA_LEN: u64 = 0x30;
const FIFO_MAX: u32 = 0x1_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mtp {
    /// The first window of the ASC, the mailbox in it.
    pub asc: (u64, u64),
    pub mailbox: (u64, u64),
    pub config: (u64, u64),
    pub data: (u64, u64),
    pub fifo: u32,
    /// The mapper the DMA of MTP goes through, by its ADT phandle.
    pub iommu_parent: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtpError {
    Adt(AdtError),
    /// Windows not where the layout puts them, or too small.
    Layout,
    /// No `iommu-parent`, or MTP and its transport naming different ones.
    Iommu,
    Fifo,
}

impl From<AdtError> for MtpError {
    fn from(e: AdtError) -> Self {
        MtpError::Adt(e)
    }
}

/// MTP and its DockChannel, None when the ADT has no MTP.
pub fn find(adt: &Adt<'_>) -> Option<Result<Mtp, MtpError>> {
    let mtp = adt.path("/arm-io/mtp")?;
    Some(read(adt, mtp.is_compatible("iop,ascwrap-v6")))
}

fn read(adt: &Adt<'_>, asc: bool) -> Result<Mtp, MtpError> {
    let mtp = Lineage::<4>::of(adt, "/arm-io/mtp").ok_or(MtpError::Layout)?;
    let (base, size) = mtp.reg(0)?;
    if !asc || size < MAILBOX_AT + MAILBOX_LEN || base.checked_add(size).is_none() {
        return Err(MtpError::Layout);
    }
    let iommu_parent = mtp.node().u32("iommu-parent").map_err(|_| MtpError::Iommu)?;
    let dc = Lineage::<4>::of(adt, "/arm-io/dockchannel-mtp").ok_or(MtpError::Layout)?;
    if !dc.node().is_compatible("dockchannel,t8002") {
        return Err(MtpError::Layout);
    }
    let first = dc.reg(0)?.0;
    let mut w = [(0u64, 0u64); 6];
    for (i, slot) in w.iter_mut().enumerate() {
        *slot = dc.reg(i)?;
        if slot.0.checked_sub(first) != Some(WINDOWS[i]) {
            return Err(MtpError::Layout);
        }
    }
    if dc.reg(6).is_ok() || w[CONFIG].1 < CONFIG_LEN || w[DATA].1 < DATA_LEN {
        return Err(MtpError::Layout);
    }
    let transport = dc.node().child("mtp-transport").ok_or(MtpError::Iommu)?;
    if transport.u32("iommu-parent").ok() != Some(iommu_parent) {
        return Err(MtpError::Iommu);
    }
    let fifo = dc.node().u32("fifo-size").map_err(|_| MtpError::Fifo)?;
    if fifo == 0 || fifo > FIFO_MAX {
        return Err(MtpError::Fifo);
    }
    let mailbox = (base + MAILBOX_AT, MAILBOX_LEN);
    Ok(Mtp { asc: (base, size), mailbox, config: w[CONFIG], data: w[DATA], fifo, iommu_parent })
}
