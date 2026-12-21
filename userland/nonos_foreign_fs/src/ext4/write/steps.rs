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

//! The steps the writes are made of: a path split into its directory and a
//! name the writer may add, and the blocks a file holds, data and extent
//! nodes both, so a replace or a removal frees every one.

use alloc::vec;
use alloc::vec::Vec;

use super::super::extent::runs as extent_runs;
use super::super::inode::Inode;
use super::super::volume::Ext4;
use crate::le::{u16_at, u32_at};
use crate::{FsError, SectorsMut};

const INDEX_FL: u32 = 0x1000;

/// The directory a path names the parent of, its inode, and the last name.
pub(super) fn split<'a, S: SectorsMut>(
    v: &mut Ext4<S>,
    path: &'a str,
) -> Result<(u32, Inode, &'a [u8]), FsError> {
    let path = path.trim_end_matches('/');
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let bad =
        name.is_empty() || name.len() > 255 || name == "." || name == ".." || name.contains('\0');
    if bad {
        return Err(FsError::BadName);
    }
    let (ino, node) = v.resolve(dir)?;
    if !node.is_dir() {
        return Err(FsError::NotDir);
    }
    if node.flags & INDEX_FL != 0 {
        return Err(FsError::Refused("a write into an indexed ext4 directory"));
    }
    Ok((ino, node, name.as_bytes()))
}

/// The physical blocks of `node`, in logical order; a hole is refused.
pub(super) fn held<S: SectorsMut>(v: &mut Ext4<S>, node: &Inode) -> Result<Vec<u64>, FsError> {
    let mut out = Vec::new();
    for r in extent_runs(v, &node.root, node.size, node.seed)? {
        if r.logical != out.len() as u64 {
            return Err(FsError::Refused("a rewrite of an ext4 file with holes"));
        }
        out.extend(r.physical..r.physical + r.len);
    }
    Ok(out)
}

/// Every block `node` owns: its data, and the extent node blocks under its
/// root, found by walking the index entries down to the leaves.
pub(super) fn owned<S: SectorsMut>(v: &mut Ext4<S>, node: &Inode) -> Result<Vec<u64>, FsError> {
    let mut out = held(v, node)?;
    let bb = v.geo.block_bytes as usize;
    let mut todo: Vec<Vec<u8>> = vec![node.root.to_vec()];
    while let Some(n) = todo.pop() {
        if u16_at(&n, 6) == 0 {
            continue;
        }
        for k in 0..u16_at(&n, 2) as usize {
            let e = &n[12 + 12 * k..24 + 12 * k];
            let child = (u16_at(e, 8) as u64) << 32 | u32_at(e, 4) as u64;
            if child == 0 || child >= v.geo.blocks || out.len() > v.geo.blocks as usize {
                return Err(FsError::Corrupt("extent index outside the volume"));
            }
            out.push(child);
            let mut block = vec![0u8; bb];
            v.bytes(child * bb as u64, &mut block)?;
            todo.push(block);
        }
    }
    Ok(out)
}
