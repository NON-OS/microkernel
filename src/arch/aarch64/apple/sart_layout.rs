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

//! The entries of the Apple SART, the filter that lets a DMA through only to
//! the physical ranges it lists, in each layout with a public source
//! (AsahiLinux/linux at 8488d50bbc52, drivers/soc/apple/sart.c). All have 16
//! entries: a config register each from 0x00 and an address register each
//! from 0x40, in units of 4 KiB. Version 0 (t8015) and 2 (t8103) keep the
//! length in the config register beside the flags; version 3 (t6000) has a
//! length register each from 0x80. The bits of the flags have no known
//! meaning one by one, only the value that allows.
//!
//! The M5 names its SART `sart,coastguard` (docs/hardware/apple-m5-j813-adt.tsv,
//! sart-ans@75C50000), a layout with no public source: it is refused by name.

pub use super::sart_error::SartError;

pub const ENTRIES: usize = 16;
/// The unit of an address and of a length.
pub const GRANULE: u64 = 4096;
/// The end of what an address register names.
const PA_END: u64 = GRANULE << 32;
const CONFIG: u32 = 0x00;
const PADDR: u32 = 0x40;
const SIZE: u32 = 0x80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SartVersion {
    V0,
    V2,
    V3,
}

/// The registers of one entry as they read. `size` is 0 before version 3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub config: u32,
    pub paddr: u32,
    pub size: u32,
}

impl SartVersion {
    /// The layout a node of this name has.
    pub fn select(compatible: &[u8]) -> Result<Self, SartError> {
        match compatible {
            b"apple,t8015-sart" => Ok(SartVersion::V0),
            b"apple,t8103-sart" => Ok(SartVersion::V2),
            b"apple,t6000-sart" => Ok(SartVersion::V3),
            b"sart,coastguard" => Err(SartError::Coastguard),
            _ => Err(SartError::Unknown),
        }
    }

    /// The most granules one entry holds, the mask of its length field.
    pub const fn granules_max(self) -> u32 {
        match self {
            SartVersion::V0 => 0x7_ffff,
            SartVersion::V2 => 0xff_ffff,
            SartVersion::V3 => 0x3fff_ffff,
        }
    }

    /// Offsets of the config, address and, in version 3, length registers.
    pub const fn offsets(self, index: usize) -> (u32, u32, Option<u32>) {
        let at = 4 * index as u32;
        let size = match self {
            SartVersion::V3 => Some(SIZE + at),
            _ => None,
        };
        (CONFIG + at, PADDR + at, size)
    }

    /// The entry that allows `[pa, pa + len)`.
    pub fn encode(self, pa: u64, len: u64) -> Result<Entry, SartError> {
        if len == 0 {
            return Err(SartError::Empty);
        }
        if !pa.is_multiple_of(GRANULE) || !len.is_multiple_of(GRANULE) {
            return Err(SartError::Unaligned);
        }
        pa.checked_add(len).filter(|&end| end <= PA_END).ok_or(SartError::Overflow)?;
        let paddr = u32::try_from(pa / GRANULE).map_err(|_| SartError::Overflow)?;
        let n = u32::try_from(len / GRANULE).map_err(|_| SartError::TooLong)?;
        if n > self.granules_max() {
            return Err(SartError::TooLong);
        }
        Ok(match self {
            SartVersion::V0 => Entry { config: 0xf << 24 | n, paddr, size: 0 },
            SartVersion::V2 => Entry { config: 0xff << 24 | n, paddr, size: 0 },
            SartVersion::V3 => Entry { config: 0xff, paddr, size: n },
        })
    }

    /// The range an entry names, `[start, end)`, whoever set it.
    pub fn range(self, e: Entry) -> (u64, u64) {
        let n = match self {
            SartVersion::V3 => e.size,
            _ => e.config & self.granules_max(),
        };
        let start = u64::from(e.paddr) * GRANULE;
        (start, start + u64::from(n) * GRANULE)
    }
}
