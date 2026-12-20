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

//! One entry of the allocation table: where a chain goes after a cluster.
//! A pointer outside the data clusters is corruption, not a link.

use super::boot::Width;
use super::volume::Fat;
use crate::{FsError, Sectors};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Link {
    Free,
    Next(u32),
    End,
    Bad,
}

pub(super) fn link<S: Sectors>(fat: &mut Fat<S>, cluster: u32) -> Result<Link, FsError> {
    let g = fat.geo;
    if cluster < 2 || cluster > g.clusters + 1 {
        return Err(FsError::Corrupt("cluster out of range"));
    }
    let n = cluster as u64;
    let (at, len) = match g.width {
        Width::Fat12 => (n + n / 2, 2),
        Width::Fat16 => (n * 2, 2),
        Width::Fat32 => (n * 4, 4),
    };
    let mut b = [0u8; 4];
    fat.table_bytes(g.fat_offset + at, &mut b[..len])?;
    let raw = u32::from_le_bytes(b);
    let (v, end, bad) = match g.width {
        Width::Fat12 if n % 2 == 1 => (raw >> 4, 0xFF8, 0xFF7),
        Width::Fat12 => (raw & 0xFFF, 0xFF8, 0xFF7),
        Width::Fat16 => (raw, 0xFFF8, 0xFFF7),
        Width::Fat32 => (raw & 0x0FFF_FFFF, 0x0FFF_FFF8, 0x0FFF_FFF7),
    };
    Ok(match v {
        0 => Link::Free,
        _ if v >= end => Link::End,
        _ if v == bad => Link::Bad,
        _ if v < 2 || v > g.clusters + 1 => return Err(FsError::Corrupt("link out of range")),
        _ => Link::Next(v),
    })
}
