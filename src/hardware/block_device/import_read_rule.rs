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
//! the one pure rule that decides a request before anything is pinned or
//! lent. The drive writes whole sectors into whole pages, so the request
//! is held to the extent of the import and the buffer to the caller mapping
//! here, and nothing past what it returns is ever lent or read.
//! kernel_proofs::import_read holds it exhaustively over small extents,
//! offsets, lengths and buffers.

pub const SECTOR: u64 = 512;
pub const PAGE: u64 = 4096;

/// A plan import: its first sector and its length in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    pub lba: u64,
    pub bytes: u64,
}

/// What the caller asks: bytes `offset..offset + len` of the import into
/// its memory at `buf`, which it holds mapped for `buf_len` bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ask {
    pub offset: u64,
    pub len: u64,
    pub buf: u64,
    pub buf_len: u64,
}

/// The read the drive is given: `sectors` from `lba`, into `pages` whole
/// pages from `buf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Read {
    pub lba: u64,
    pub sectors: u64,
    pub pages: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Nothing asked.
    Empty,
    /// The offset, the length or the buffer is not where the drive and the
    /// lending can start and end: whole sectors, the tail of the file excepted,
    /// into a page-aligned buffer.
    Unaligned,
    /// The range runs past the import.
    PastExtent,
    /// The sectors the drive writes do not fit the mapping of the caller.
    BufferShort,
    /// More pages than one lending may carry.
    TooLong,
    /// An address or sector number would not fit 64 bits.
    Overflow,
}

/// The read for `ask` on `extent`, lending at most `ceiling` pages.
pub fn plan(extent: Extent, ask: Ask, ceiling: u64) -> Result<Read, Refusal> {
    if ask.len == 0 {
        return Err(Refusal::Empty);
    }
    let end = ask.offset.checked_add(ask.len).ok_or(Refusal::Overflow)?;
    if end > extent.bytes {
        return Err(Refusal::PastExtent);
    }
    let tail = end == extent.bytes;
    if !ask.offset.is_multiple_of(SECTOR)
        || (!ask.len.is_multiple_of(SECTOR) && !tail)
        || !ask.buf.is_multiple_of(PAGE)
    {
        return Err(Refusal::Unaligned);
    }
    let sectors = ask.len.div_ceil(SECTOR);
    let written = sectors * SECTOR;
    if written > ask.buf_len || ask.buf.checked_add(written).is_none() {
        return Err(Refusal::BufferShort);
    }
    let pages = written.div_ceil(PAGE);
    if pages > ceiling {
        return Err(Refusal::TooLong);
    }
    let lba = extent.lba.checked_add(ask.offset / SECTOR).ok_or(Refusal::Overflow)?;
    lba.checked_add(sectors).ok_or(Refusal::Overflow)?;
    Ok(Read { lba, sectors, pages })
}

/// Whether `sectors` 512-byte sectors from `lba` are whole logical blocks
/// of a drive whose block is `block` bytes. A drive lent to reads whole
/// blocks only: a run that starts or ends inside one is refused before
/// anything is lent, and the caller reads the copying way.
pub fn whole_blocks(lba: u64, sectors: u64, block: u64) -> bool {
    if block < SECTOR || !block.is_power_of_two() || lba.checked_add(sectors).is_none() {
        return false;
    }
    let per = block / SECTOR;
    lba.is_multiple_of(per) && sectors.is_multiple_of(per)
}
