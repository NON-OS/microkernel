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

//! The bitmaps of a group, blocks or inodes: read whole, and written back
//! with the free count of the group moved and the bitmap checksum made
//! again. Claiming and freeing are `blocks.rs` and `inodes.rs`.

use alloc::vec;
use alloc::vec::Vec;

use super::super::csum::crc32c;
use super::super::volume::Ext4;
use super::meta::{put_desc, Desc, Meta};
use crate::{write_at, FsError, SectorsMut};

/// Which bitmap: the blocks one or the inodes one.
#[derive(Clone, Copy)]
pub(super) enum Map {
    Blocks,
    Inodes,
}

impl Map {
    fn at(self) -> (usize, usize) {
        match self {
            Map::Blocks => (0x00, 0x20),
            Map::Inodes => (0x04, 0x24),
        }
    }
    fn free(self) -> (usize, usize) {
        match self {
            Map::Blocks => (0x0C, 0x2C),
            Map::Inodes => (0x0E, 0x2E),
        }
    }
    fn sum(self) -> (usize, usize) {
        match self {
            Map::Blocks => (0x18, 0x38),
            Map::Inodes => (0x1A, 0x3A),
        }
    }
}

/// The bitmap of `d`, `bits` long, read whole.
pub(super) fn read_map<S: SectorsMut>(
    v: &mut Ext4<S>,
    d: &Desc,
    map: Map,
) -> Result<(u64, Vec<u8>), FsError> {
    let (lo, hi) = map.at();
    let block = d.get(lo, hi, 4);
    if block == 0 || block >= v.geo.blocks {
        return Err(FsError::Corrupt("ext4 bitmap outside the volume"));
    }
    let mut bits = vec![0u8; v.geo.block_bytes as usize];
    let at = block * v.geo.block_bytes as u64;
    v.bytes(at, &mut bits)?;
    Ok((at, bits))
}

/// Writes the bitmap, then the descriptor with its free count moved by
/// `delta` and the bitmap checksum over the `bits` it covers.
pub(super) fn write_map<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &Meta,
    d: &mut Desc,
    map: Map,
    (at, bitmap): (u64, &[u8]),
    bits: u32,
    delta: i64,
) -> Result<(), FsError> {
    write_at(v.dev_mut(), at, bitmap)?;
    let (lo, hi) = map.free();
    let free = d.get(lo, hi, 2).saturating_add_signed(delta);
    d.set(lo, hi, 2, free);
    if let Some(seed) = m.seed {
        let (lo, hi) = map.sum();
        d.set(lo, hi, 2, crc32c(seed, &bitmap[..bits as usize / 8]) as u64);
    }
    put_desc(v, m, d)
}
