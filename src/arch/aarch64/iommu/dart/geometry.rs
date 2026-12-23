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

//! What a t8110 DART says of itself in PARAMS3 and PARAMS4, and the page
//! tables that follow from it (io-pgtable-dart.c, `APPLE_DART2`): 16 KiB
//! pages, 2048 eight-byte entries a table, an output address of 36 or 42
//! bits, an input address no wider than the output, and two table levels
//! for a 36-bit input or three past it, the DART then in four-level mode.

pub const PAGE_SHIFT: u32 = 14;
pub const PAGE: u64 = 1 << PAGE_SHIFT;
/// Index bits a level resolves: a 16 KiB table of 8-byte entries.
pub const LEVEL_BITS: u32 = PAGE_SHIFT - 3;
pub const ENTRIES: usize = 1 << LEVEL_BITS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geometry {
    /// Input (device) address bits.
    pub ias: u32,
    /// Output (physical) address bits.
    pub oas: u32,
    pub streams: u32,
    /// Table levels a walk reads, the root first.
    pub levels: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// An output width the page tables cannot express (36 or 42 only).
    OutputWidth(u32),
    /// An input wider than the output, or narrower than one page.
    InputWidth(u32),
    /// No streams, or more than 256.
    Streams(u32),
}

/// The geometry PARAMS3 and PARAMS4 give, or why the tables cannot serve it.
pub fn from_params(params3: u32, params4: u32) -> Result<Geometry, Refused> {
    let oas = (params3 >> 24) & 0x3f;
    let ias = (params3 >> 16) & 0x3f;
    let streams = params4 & 0x1ff;
    if oas != 36 && oas != 42 {
        return Err(Refused::OutputWidth(oas));
    }
    if ias > oas || ias <= PAGE_SHIFT {
        return Err(Refused::InputWidth(ias));
    }
    if streams == 0 || streams > super::regs::MAX_STREAMS {
        return Err(Refused::Streams(streams));
    }
    let levels = (ias - PAGE_SHIFT).div_ceil(LEVEL_BITS).max(2);
    Ok(Geometry { ias, oas, streams, levels })
}

impl Geometry {
    /// The TCR four-level bit: set for an input past 36 bits.
    pub fn four_level(&self) -> bool {
        self.ias > 36
    }

    /// Whether tables built for one are walked alike by the other: the same
    /// widths, so the same levels, indices and entries.
    pub fn same_walk(&self, other: &Self) -> bool {
        (self.ias, self.oas, self.levels) == (other.ias, other.oas, other.levels)
    }

    /// The entry `iova` uses in a table at `level`, 0 the root.
    pub fn index(&self, iova: u64, level: u32) -> usize {
        let shift = PAGE_SHIFT + LEVEL_BITS * (self.levels - 1 - level);
        ((iova >> shift) as usize) & (ENTRIES - 1)
    }

    /// The first device address past what the tables reach.
    pub fn iova_end(&self) -> u64 {
        1 << self.ias
    }
}
