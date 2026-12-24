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

//! Namespace 1 as the ANS describes it, from its Identify page (NVMe NVM
//! command set 1.0, 4.1.5.1): how many blocks it has. The page is not
//! trusted: a namespace with no blocks, a format outside its table, metadata,
//! or blocks of a size but 4096 bytes is refused. m1n1 reads these SSDs in
//! blocks of 4096 bytes alone (src/nvme.c at 1c6e5d8914, `nvme_read`).

use super::ans_buffer::PAGE;

/// Bytes of the page read: through the last of the 16 formats.
pub const IDENTIFY_BYTES: usize = 192;
/// The exponent of a block of `PAGE` bytes.
const SHIFT: u8 = PAGE.trailing_zeros() as u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadNamespace {
    Empty,
    Format,
    Metadata,
    BlockSize,
    /// More bytes than 64 bits count.
    TooLarge,
}

/// Namespace 1, of blocks of `PAGE` bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Namespace {
    blocks: u64,
}

impl Namespace {
    pub fn parse(page: &[u8; IDENTIFY_BYTES]) -> Result<Self, BadNamespace> {
        let mut nsze = [0; 8];
        nsze.copy_from_slice(&page[..8]);
        let blocks = u64::from_le_bytes(nsze);
        if blocks == 0 {
            return Err(BadNamespace::Empty);
        }
        let (last_format, flbas) = (page[25], page[26]);
        let index = flbas & 0xf;
        // Bits 6:5 extend the index past the 16 formats read here.
        if flbas & 0x60 != 0 || index > last_format {
            return Err(BadNamespace::Format);
        }
        let at = 128 + 4 * usize::from(index);
        if page[at] != 0 || page[at + 1] != 0 {
            return Err(BadNamespace::Metadata);
        }
        if page[at + 2] != SHIFT {
            return Err(BadNamespace::BlockSize);
        }
        blocks.checked_mul(PAGE).ok_or(BadNamespace::TooLarge)?;
        Ok(Namespace { blocks })
    }

    pub fn blocks(&self) -> u64 {
        self.blocks
    }
}
