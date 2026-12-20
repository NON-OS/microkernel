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

//! The extent tree of a file flattened into its runs. Each node is checked
//! before its entries are used: the magic, a count within the room, a
//! depth one below its parent, and every block on the volume. Runs must not
//! overlap. An uninitialized run reads as zero, as a hole does.

use alloc::vec;
use alloc::vec::Vec;

use super::volume::Ext4;
use crate::le::{u16_at, u32_at};
use crate::{FsError, Sectors};

const MAGIC: u16 = 0xF30A;
const MOST_DEPTH: u16 = 5;
const UNINIT: u32 = 32_768;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Run {
    pub logical: u64,
    pub len: u64,
    pub physical: u64,
    /// Allocated but never written: reads as zero.
    pub zero: bool,
}

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

/// Every run of the tree whose root is `root`, in logical order. A file of
/// `size` bytes needs no more runs than it has blocks, and every node holds
/// at least one entry, so runs and nodes together come to at most twice its
/// blocks; a tree that claims more is corrupt and its walk stops there.
pub(super) fn runs<S: Sectors>(
    v: &mut Ext4<S>,
    root: &[u8],
    size: u64,
    seed: Option<u32>,
) -> Result<Vec<Run>, FsError> {
    let mut out = Vec::new();
    let most = size.div_ceil(v.geo.block_bytes as u64) as usize;
    let mut left = 2 * most + 4;
    walk(v, root, None, &mut out, &mut left, seed)?;
    if out.len() > most {
        return Err(bad("more extents than blocks"));
    }
    out.sort_by_key(|r| r.logical);
    if out.windows(2).any(|w| w[0].logical + w[0].len > w[1].logical) {
        return Err(bad("extents overlap"));
    }
    Ok(out)
}

fn walk<S: Sectors>(
    v: &mut Ext4<S>,
    node: &[u8],
    want_depth: Option<u16>,
    out: &mut Vec<Run>,
    left: &mut usize,
    seed: Option<u32>,
) -> Result<(), FsError> {
    let (count, max, depth) = (u16_at(node, 2) as usize, u16_at(node, 4) as usize, u16_at(node, 6));
    if u16_at(node, 0) != MAGIC || count > max || 12 + 12 * max > node.len() {
        return Err(bad("extent node header"));
    }
    if depth > MOST_DEPTH || want_depth.is_some_and(|d| d != depth) {
        return Err(bad("extent tree depth"));
    }
    // A node in a block, not the root in the inode, ends in a checksum
    // tail after the room its header names.
    if let (Some(s), Some(_)) = (seed, want_depth) {
        super::csum::tail(s, node, 12 + 12 * max, 12 + 12 * max, "ext4 extent block checksum")?;
    }
    let blocks = v.geo.blocks;
    for e in node[12..12 + 12 * count].chunks_exact(12) {
        if depth == 0 {
            let raw = u16_at(e, 4) as u32;
            let (len, zero) = if raw > UNINIT { (raw - UNINIT, true) } else { (raw, false) };
            let physical = (u16_at(e, 6) as u64) << 32 | u32_at(e, 8) as u64;
            if len == 0 || physical + len as u64 > blocks {
                return Err(bad("extent outside the volume"));
            }
            *left = left.checked_sub(1).ok_or(bad("more extents than blocks"))?;
            out.push(Run { logical: u32_at(e, 0) as u64, len: len as u64, physical, zero });
            continue;
        }
        let child = (u16_at(e, 8) as u64) << 32 | u32_at(e, 4) as u64;
        if child == 0 || child >= blocks {
            return Err(bad("extent index outside the volume"));
        }
        *left = left.checked_sub(1).ok_or(bad("more extent nodes than blocks"))?;
        let mut block = vec![0u8; v.geo.block_bytes as usize];
        v.bytes(child * v.geo.block_bytes as u64, &mut block)?;
        walk(v, &block, Some(depth - 1), out, left, seed)?;
    }
    Ok(())
}
