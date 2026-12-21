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

//! File bytes along the runs of an extent tree. A block no run covers is a
//! hole and reads as zero, as does a run allocated and never written.

use super::extent::runs;
use super::inode::Inode;
use super::volume::Ext4;
use crate::{FsError, Sectors};

/// Bytes of `node` from `offset` into `out`, never past its size; how many.
pub(super) fn read<S: Sectors>(
    v: &mut Ext4<S>,
    node: &Inode,
    offset: u64,
    out: &mut [u8],
) -> Result<usize, FsError> {
    if !node.has_extents() {
        return Err(FsError::Refused("an ext4 file in the block map of ext2 and ext3"));
    }
    if offset >= node.size || out.is_empty() {
        return Ok(0);
    }
    let want = (node.size - offset).min(out.len() as u64) as usize;
    let bb = v.geo.block_bytes as u64;
    let map = runs(v, &node.root, node.size, node.seed)?;
    let mut done = 0;
    while done < want {
        let at = offset + done as u64;
        let (blk, within) = (at / bb, at % bb);
        let left = (want - done) as u64;
        let i = map.partition_point(|r| r.logical + r.len <= blk);
        // The bytes to the end of the run here, or of the hole before the next.
        let (span, from) = match map.get(i) {
            Some(r) if r.logical <= blk => {
                let from = (!r.zero).then(|| (r.physical + blk - r.logical) * bb + within);
                ((r.logical + r.len - blk) * bb - within, from)
            }
            Some(r) => ((r.logical - blk) * bb - within, None),
            None => (left, None),
        };
        let n = span.min(left) as usize;
        match from {
            Some(start) => v.bytes(start, &mut out[done..done + n])?,
            None => out[done..done + n].fill(0),
        }
        done += n;
    }
    Ok(want)
}
