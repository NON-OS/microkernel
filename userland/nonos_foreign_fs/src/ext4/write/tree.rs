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

//! A file's blocks as an extent tree: runs of blocks next to each other,
//! four of them in the inode itself, or, for more, one leaf block the inode
//! points to, sealed with its checksum. A file needing more runs than one
//! leaf holds is refused rather than given a deeper tree.

use alloc::vec;
use alloc::vec::Vec;

use super::super::crc::crc32c;

const MAGIC: u16 = 0xF30A;
const MOST_RUN: u64 = 32_768;

/// (first logical block, length, first physical block) of each run.
pub(super) fn runs(blocks: &[u64]) -> Vec<(u32, u16, u64)> {
    let mut out: Vec<(u32, u16, u64)> = Vec::new();
    for (i, &b) in blocks.iter().enumerate() {
        match out.last_mut() {
            Some(r) if r.2 + r.1 as u64 == b && (r.1 as u64) < MOST_RUN => r.1 += 1,
            _ => out.push((i as u32, 1, b)),
        }
    }
    out
}

fn header(n: usize, max: usize, depth: u16) -> [u8; 12] {
    let mut h = [0u8; 12];
    h[0..2].copy_from_slice(&MAGIC.to_le_bytes());
    h[2..4].copy_from_slice(&(n as u16).to_le_bytes());
    h[4..6].copy_from_slice(&(max as u16).to_le_bytes());
    h[6..8].copy_from_slice(&depth.to_le_bytes());
    h
}

fn leaf_entry(r: &(u32, u16, u64)) -> [u8; 12] {
    let mut e = [0u8; 12];
    e[0..4].copy_from_slice(&r.0.to_le_bytes());
    e[4..6].copy_from_slice(&r.1.to_le_bytes());
    e[6..8].copy_from_slice(&((r.2 >> 32) as u16).to_le_bytes());
    e[8..12].copy_from_slice(&(r.2 as u32).to_le_bytes());
    e
}

/// Whether the runs need a leaf block beside the inode.
pub(super) fn needs_leaf(runs: &[(u32, u16, u64)]) -> bool {
    runs.len() > 4
}

/// The inode root for `runs`, kept in the inode when they fit, else an
/// index naming `leaf`, with the leaf block made and sealed.
pub(super) fn build(
    runs: &[(u32, u16, u64)],
    leaf: Option<u64>,
    block_bytes: usize,
    iseed: Option<u32>,
) -> Result<([u8; 60], Option<Vec<u8>>), crate::FsError> {
    let mut root = [0u8; 60];
    let Some(leaf_at) = leaf else {
        root[..12].copy_from_slice(&header(runs.len(), 4, 0));
        for (i, r) in runs.iter().enumerate() {
            root[12 + 12 * i..24 + 12 * i].copy_from_slice(&leaf_entry(r));
        }
        return Ok((root, None));
    };
    let max = (block_bytes - 12) / 12;
    if runs.len() > max {
        return Err(crate::FsError::Refused(
            "an ext4 file in more pieces than one extent block holds",
        ));
    }
    let mut block = vec![0u8; block_bytes];
    block[..12].copy_from_slice(&header(runs.len(), max, 0));
    for (i, r) in runs.iter().enumerate() {
        block[12 + 12 * i..24 + 12 * i].copy_from_slice(&leaf_entry(r));
    }
    if let Some(s) = iseed {
        let tail = 12 + 12 * max;
        let sum = crc32c(s, &block[..tail]);
        block[tail..tail + 4].copy_from_slice(&sum.to_le_bytes());
    }
    root[..12].copy_from_slice(&header(1, 4, 1));
    root[16..20].copy_from_slice(&(leaf_at as u32).to_le_bytes());
    root[20..22].copy_from_slice(&((leaf_at >> 32) as u16).to_le_bytes());
    Ok((root, Some(block)))
}
