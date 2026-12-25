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

//! Names in a directory: one looked for, block by block, and one added
//! where a record has room, the directory grown by one block when none has.

use alloc::vec;
use alloc::vec::Vec;

use super::super::inode::Inode;
use super::super::volume::Ext4;
use super::blocks::{blocks, free_blocks};
use super::dirent::{empty, insert};
use super::fresh::set_size;
use super::meta::Meta;
use super::node;
use super::steps::{held, owned};
use super::tail::{has_tail, seal};
use super::tree::{build, needs_leaf, runs};
use crate::le::{u16_at, u32_at};
use crate::{write_at, FsError, SectorsMut};

/// The inode and file type `name` names in the directory `dir`.
pub(super) fn find<S: SectorsMut>(
    v: &mut Ext4<S>,
    dir: &Inode,
    name: &[u8],
) -> Result<Option<(u32, u8)>, FsError> {
    let bb = v.geo.block_bytes as usize;
    for b in held(v, dir)? {
        let mut block = vec![0u8; bb];
        v.bytes(b * bb as u64, &mut block)?;
        let mut at = 0;
        while at + 8 <= bb {
            let rec = u16_at(&block, at + 4) as usize;
            if rec < 8 || at + rec > bb {
                return Err(FsError::Corrupt("directory record"));
            }
            let len = block[at + 6] as usize;
            if u32_at(&block, at) != 0 && block.get(at + 8..at + 8 + len) == Some(name) {
                return Ok(Some((u32_at(&block, at), block[at + 7])));
            }
            at += rec;
        }
    }
    Ok(None)
}

/// Adds `name` for `ino` to the directory inode `dir`, growing it by one
/// block when no block has room.
pub(super) fn add<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &mut Meta,
    dir: (u32, &Inode),
    name: &[u8],
    ino: u32,
    ft: u8,
) -> Result<(), FsError> {
    let bb = v.geo.block_bytes as usize;
    let list = held(v, dir.1)?;
    for &b in &list {
        let mut block = vec![0u8; bb];
        v.bytes(b * bb as u64, &mut block)?;
        let sealed = m.seed.is_some() && has_tail(&block);
        if insert(&mut block, sealed, name, ino, ft)? {
            if let (true, Some(s)) = (sealed, dir.1.seed) {
                seal(&mut block, s);
            }
            return write_at(v.dev_mut(), b * bb as u64, &block);
        }
    }
    let new = blocks(v, m, 1)?[0];
    let mut block = empty(bb, m.seed.is_some());
    insert(&mut block, m.seed.is_some(), name, ino, ft)?;
    if let Some(s) = dir.1.seed {
        seal(&mut block, s);
    }
    write_at(v.dev_mut(), new * bb as u64, &block)?;
    regrow(v, m, dir, list, new)
}

/// Points directory `dir` at its blocks `list` and `new` after them: the
/// extents kept in the inode while they fit, else a fresh leaf block. An
/// extent node it had before is freed once the inode no longer names it.
fn regrow<S: SectorsMut>(
    v: &mut Ext4<S>,
    m: &mut Meta,
    dir: (u32, &Inode),
    mut list: Vec<u64>,
    new: u64,
) -> Result<(), FsError> {
    let bb = v.geo.block_bytes as usize;
    let old_nodes: Vec<u64> = owned(v, dir.1)?.into_iter().filter(|b| !list.contains(b)).collect();
    list.push(new);
    let r = runs(&list);
    let leaf = if needs_leaf(&r) { Some(blocks(v, m, 1)?[0]) } else { None };
    let (root, leaf_block) = build(&r, leaf, bb, dir.1.seed)?;
    if let (Some(at), Some(b)) = (leaf, leaf_block) {
        write_at(v.dev_mut(), at * bb as u64, &b)?;
    }
    let mut raw = node::read(v, dir.0)?;
    raw[0x28..0x64].copy_from_slice(&root);
    let sectors = (list.len() + leaf.is_some() as usize) as u64 * bb as u64 / 512;
    set_size(&mut raw, dir.1.size + bb as u64, sectors);
    node::write(v, m, dir.0, &mut raw)?;
    v.dev_mut().flush()?;
    free_blocks(v, m, &old_nodes)
}
