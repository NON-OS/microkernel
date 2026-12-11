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
//! Tide direct read of a plan import (docs/kernel/tide-direct-read.md):
//! bytes of a model file laid on the disk as a plaintext import, read by the
//! drive straight into a surface the reader holds attached, which the
//! kernel lends the driver of the drive write only for this one call.
//!
//! The import is the plan one file of the length the reader names; the
//! kernel vouches for nothing of its bytes, which the reader checks against
//! the digests it pins. The drive is reached only inside the volume
//! I/O and only for sectors of that import (the bounds rule), and the lend
//! leaves the domain of the driver on every path out. Its IOVA run goes back only
//! after a read the driver answered; after one that timed out or failed the
//! run is held until the driver restarts, so a write still queued on the
//! drive cannot land in the frames of a later lend.

use super::direct_pick::one_of_length;
use super::error::VolumeError;
use super::plan_read::read_plan;
use crate::hardware::block_device::import_read_rule::{
    plan, whole_blocks, Ask, Extent, Refusal, PAGE, SECTOR,
};
use crate::hardware::block_device::{lent_reader, BlockDeviceError};
use crate::hardware::broker::dma::import::{
    after_read, give_back, hold_back, lend_surface, AfterRead, LendRefusal, LEND_PAGES_MAX,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirectError {
    /// The plan has no file of that length, or more than one.
    NoImport,
    /// The driver of the disk reads only into its own buffers, or the read
    /// starts or ends inside one of the logical blocks of the drive: none is lent.
    NoLend,
    Volume(VolumeError),
    Device(BlockDeviceError),
    Lend(LendRefusal),
    Bounds(Refusal),
}

/// Bytes `offset..offset + len` of the plan import of `import_bytes`
/// bytes, into `lender` surface `handle` from its first byte. Returns `len`.
pub(crate) fn direct_read(
    lender: u32,
    handle: u64,
    import_bytes: u64,
    offset: u64,
    len: u64,
) -> Result<u64, DirectError> {
    let laid = read_plan().map_err(DirectError::Volume)?;
    let (lba, bytes) = one_of_length(laid.imports(), import_bytes).ok_or(DirectError::NoImport)?;
    let _io = crate::fs::cryptoblock::volume_scope().map_err(DirectError::Device)?;
    let (lent_read, driver) =
        lent_reader().map_err(DirectError::Device)?.ok_or(DirectError::NoLend)?;
    // Planned before anything is lent, against the ceiling; the lend then
    // carries the pages the read writes and none of the others of the surface.
    let ceiling = LEND_PAGES_MAX as u64;
    let ask = Ask { offset, len, buf: 0, buf_len: ceiling * PAGE };
    let r = plan(Extent { lba, bytes }, ask, ceiling).map_err(DirectError::Bounds)?;
    let span =
        usize::try_from(r.sectors * SECTOR).map_err(|_| DirectError::Bounds(Refusal::Overflow))?;
    let pages = usize::try_from(r.pages).map_err(|_| DirectError::Bounds(Refusal::Overflow))?;
    // A drive of larger blocks reads only whole ones to a lent IOVA: a head
    // or a tail inside a block is that of the copying path, and nothing is lent.
    let block = (lent_read.block)().map_err(DirectError::Device)?;
    if !whole_blocks(r.lba, r.sectors, u64::from(block)) {
        return Err(DirectError::NoLend);
    }
    let lent = lend_surface(lender, handle, driver, pages).map_err(DirectError::Lend)?;
    let done = (lent_read.read)(r.lba, span, lent.iova).map_err(DirectError::Device);
    // A read the driver did not answer may still land: its run is held.
    match after_read(&done) {
        AfterRead::GiveBack => give_back(driver, lent.id),
        AfterRead::Hold => hold_back(driver, lent.id),
    }
    done.map(|()| len)
}
