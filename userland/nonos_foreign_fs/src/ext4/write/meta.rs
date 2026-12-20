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

//! The superblock and group descriptors as the writer keeps them: read
//! once, their counts changed, and written back sealed with their
//! checksums. A field split into a low half and, on a 64-bit volume, a high
//! half elsewhere is read and written through `get` and `set`.

use alloc::vec;
use alloc::vec::Vec;

use super::super::crc::crc32c;
use super::super::csum::desc_sum;
use super::super::volume::Ext4;
use crate::le::{u16_at, u32_at};
use crate::{write_at, FsError, Sectors, SectorsMut};

pub(super) struct Meta {
    pub sb: [u8; 1024],
    pub seed: Option<u32>,
}

pub(super) fn load<S: Sectors>(v: &mut Ext4<S>) -> Result<Meta, FsError> {
    let mut sb = [0u8; 1024];
    v.bytes(1024, &mut sb)?;
    Ok(Meta { sb, seed: v.geo.csum })
}

/// Adds `delta` to a count of the superblock: 0x0C free blocks (with its
/// high half at 0x158), or 0x10 free inodes.
pub(super) fn count(m: &mut Meta, at: usize, delta: i64) {
    let wide = at == 0x0C && m.sb[96] & 0x80 != 0;
    let hi = if wide { u32_at(&m.sb, 0x158) as u64 } else { 0 };
    let n = (u32_at(&m.sb, at) as u64 | hi << 32).saturating_add_signed(delta);
    m.sb[at..at + 4].copy_from_slice(&(n as u32).to_le_bytes());
    if wide {
        m.sb[0x158..0x15C].copy_from_slice(&((n >> 32) as u32).to_le_bytes());
    }
}

pub(super) fn save_sb<S: SectorsMut>(v: &mut Ext4<S>, m: &mut Meta) -> Result<(), FsError> {
    if m.seed.is_some() {
        let sum = crc32c(!0, &m.sb[..0x3FC]);
        m.sb[0x3FC..].copy_from_slice(&sum.to_le_bytes());
    }
    write_at(v.dev_mut(), 1024, &m.sb)
}

pub(super) struct Desc {
    pub group: u32,
    pub at: u64,
    pub raw: Vec<u8>,
}

impl Desc {
    /// A field kept as a low half at `lo` and a high half at `hi`, each
    /// `width` bytes (2 or 4); the high half only on 64-byte descriptors.
    pub fn get(&self, lo: usize, hi: usize, width: usize) -> u64 {
        let read = |at: usize| match width {
            2 => u16_at(&self.raw, at) as u64,
            _ => u32_at(&self.raw, at) as u64,
        };
        let high = if self.raw.len() >= 64 { read(hi) } else { 0 };
        read(lo) | high << (8 * width)
    }

    pub fn set(&mut self, lo: usize, hi: usize, width: usize, v: u64) {
        let bytes = v.to_le_bytes();
        self.raw[lo..lo + width].copy_from_slice(&bytes[..width]);
        if self.raw.len() >= 64 {
            self.raw[hi..hi + width].copy_from_slice(&bytes[width..2 * width]);
        }
    }

    pub fn flags(&self) -> u16 {
        u16_at(&self.raw, 0x12)
    }
}

pub(super) fn desc<S: Sectors>(v: &mut Ext4<S>, group: u32) -> Result<Desc, FsError> {
    let g = v.geo;
    let at = g.desc_block * g.block_bytes as u64 + group as u64 * g.desc_bytes as u64;
    let mut raw = vec![0u8; g.desc_bytes as usize];
    v.bytes(at, &mut raw)?;
    Ok(Desc { group, at, raw })
}

pub(super) fn put_desc<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &Meta,
    d: &mut Desc,
) -> Result<(), FsError> {
    if let Some(seed) = m.seed {
        let sum = desc_sum(seed, d.group, &d.raw);
        d.raw[0x1E..0x20].copy_from_slice(&sum.to_le_bytes());
    }
    write_at(v.dev_mut(), d.at, &d.raw)
}
