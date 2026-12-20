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

//! What the writer needs of the boot sector beyond what a reader does: how
//! many copies of the table to keep equal, and on FAT32 the sector of the
//! FSInfo hints, which a write marks unknown rather than keep exact.

use super::super::boot::Width;
use super::super::volume::Fat;
use crate::le::u16_at;
use crate::{read_at, write_at, FsError, SectorsMut};

pub(super) struct Layout {
    pub fats: u32,
    /// The byte offset of FSInfo, on FAT32 only.
    pub fsinfo: Option<u64>,
}

pub(super) fn layout<S: SectorsMut>(fat: &mut Fat<S>) -> Result<Layout, FsError> {
    let mut bs = [0u8; 512];
    let (dev, _) = fat.parts();
    read_at(dev, 0, &mut bs)?;
    let sector = u16_at(&bs, 11) as u64;
    let fsinfo = match (fat.geo.width, u16_at(&bs, 48) as u64) {
        (Width::Fat32, n) if n > 0 && n * sector < fat.geo.fat_offset => Some(n * sector),
        _ => None,
    };
    Ok(Layout { fats: bs[16] as u32, fsinfo })
}

/// Marks the free count and the next-free hint unknown (0xFFFFFFFF), which
/// every FAT32 reader takes as "count again". Only a sector that carries
/// both FSInfo signatures is touched.
pub(super) fn forget_hints<S: SectorsMut>(fat: &mut Fat<S>, lay: &Layout) -> Result<(), FsError> {
    let Some(at) = lay.fsinfo else { return Ok(()) };
    let (dev, _) = fat.parts();
    let mut s = [0u8; 512];
    read_at(dev, at, &mut s)?;
    if &s[0..4] != b"RRaA" || &s[484..488] != b"rrAa" {
        return Ok(());
    }
    write_at(dev, at + 488, &[0xFF; 8])
}
