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

//! The memory one read of the ANS fills, and how much one read moves.

/// The page of the controller, of a PRP entry, and the block of the SSD.
pub const PAGE: u64 = 4096;
/// The most one read moves: the two pages its PRP entries name with no list.
pub const TRANSFER_MAX: u64 = 2 * PAGE;

/// Physical memory a read fills. It is held by the command and its tag, and
/// comes back only when the controller can no longer reach it.
#[derive(Debug, PartialEq, Eq)]
pub struct Buffer {
    pa: u64,
    len: u64,
}

impl Buffer {
    /// None unless page aligned, of one page or two, not at 0 (which the TCB
    /// reads as no DMA) and not past the end of the addresses.
    ///
    /// # Safety
    ///
    /// The controller writes `[pa, pa + len)`. It is memory of the caller
    /// alone, which nothing else reads or writes, and which is not freed,
    /// until this value has come back.
    pub unsafe fn new(pa: u64, len: u64) -> Option<Self> {
        let fits = pa != 0
            && pa.is_multiple_of(PAGE)
            && (len == PAGE || len == TRANSFER_MAX)
            && pa.checked_add(len).is_some();
        fits.then_some(Buffer { pa, len })
    }

    pub fn pa(&self) -> u64 {
        self.pa
    }

    /// Whole blocks, one or two.
    pub fn blocks(&self) -> u32 {
        (self.len / PAGE) as u32
    }
}
