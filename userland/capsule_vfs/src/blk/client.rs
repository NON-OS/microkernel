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

//! Reads of the package store, through the kernel.
//!
//! The block layer of the kernel picks the disk NONOS is kept on, NVMe, SATA or
//! virtio-blk, and the store writes already went there. Its reads went to
//! the virtio-blk driver by name, so on any other disk the store could not be
//! loaded. Reading through the kernel as well keeps both halves on one disk.

use nonos_libc::slice::bytes::store_read;

use super::error::BlkError;
use super::wire::{MAX_READ_BYTES, SECTOR_SIZE, STORE_END_LBA};

const EPERM: i64 = -1;
const ENODEV: i64 = -19;
const ENOSYS: i64 = -38;
const ETIMEDOUT: i64 = -110;

/// How far the store may reach, in sectors: to the disk plan, below which the
/// kernel keeps the window of the store. A smaller disk refuses the read past its
/// end by itself.
pub fn capacity() -> Result<u64, BlkError> {
    Ok(STORE_END_LBA)
}

pub fn read_blocks(lba: u64, out: &mut [u8]) -> Result<(), BlkError> {
    if out.is_empty() || !out.len().is_multiple_of(SECTOR_SIZE) || out.len() > MAX_READ_BYTES {
        return Err(BlkError::Inval);
    }
    let began = nonos_libc::mk_uptime_ms();
    let n = store_read(lba, &mut out[..]);
    super::spent::read(nonos_libc::mk_uptime_ms().saturating_sub(began).max(0) as u64);
    match n {
        n if n == out.len() as i64 => Ok(()),
        /*
         * No NONOS disk behind any driver, a kernel without the call, or a
         * vfs without the authority of the store: there is no store to read.
         */
        EPERM | ENODEV | ENOSYS => Err(BlkError::NoService),
        ETIMEDOUT => Err(BlkError::Transport(n)),
        n if n < 0 => Err(BlkError::Status(n as i32)),
        n => Err(BlkError::ShortReply(n as usize)),
    }
}

/// `out.len()` bytes from `lba` on, in as many requests as the kernel cap
/// on one takes. The table of a store with more than 255 entries is longer
/// than one request, and read whole it was refused before a byte was read.
pub fn read_span(lba: u64, out: &mut [u8]) -> Result<(), BlkError> {
    let mut at = lba;
    for piece in out.chunks_mut(MAX_READ_BYTES) {
        read_blocks(at, piece)?;
        at += (piece.len() / SECTOR_SIZE) as u64;
    }
    Ok(())
}
