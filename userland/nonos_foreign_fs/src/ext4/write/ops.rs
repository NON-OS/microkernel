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

//! A file written and a directory made on an ext4 volume, each step
//! flushed before the step that points at it. Names go only into directories of plain records; an
//! indexed directory is refused by name.

use alloc::vec;

use super::super::csum::inode_seed;
use super::super::inode;
use super::super::volume::Ext4;
use super::blocks::{blocks, free_blocks};
use super::dirent::{first, FT_DIR, FT_FILE};
use super::dirs::{add, find};
use super::fresh::{fresh, set_size};
use super::inodes::claim;
use super::meta::{load, save_sb};
use super::node::{self, S_IFDIR, S_IFREG};
use super::steps::{owned, split};
use super::tail::seal;
use super::tree::{build, needs_leaf, runs};
use crate::{write_at, FsError, SectorsMut};

impl<S: SectorsMut> Ext4<S> {
    /// Writes `data` as the whole of the file at `path`, making or replacing it.
    pub fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), FsError> {
        let mut m = load(self)?;
        let (dino, dir, name) = split(self, path)?;
        let old = match find(self, &dir, name)? {
            Some((ino, _)) => {
                let n = inode::read(self, ino)?;
                if !n.is_file() {
                    return Err(FsError::IsDir);
                }
                Some((ino, owned(self, &n)?))
            }
            None => None,
        };
        let bb = self.geo.block_bytes as usize;
        let list = blocks(self, &mut m, data.len().div_ceil(bb))?;
        let r = runs(&list);
        let leaf = if needs_leaf(&r) { Some(blocks(self, &mut m, 1)?[0]) } else { None };
        for (i, &b) in list.iter().enumerate() {
            let mut buf = vec![0u8; bb];
            let part = &data[i * bb..data.len().min((i + 1) * bb)];
            buf[..part.len()].copy_from_slice(part);
            write_at(self.dev_mut(), b * bb as u64, &buf)?;
        }
        let (ino, mut raw) = match &old {
            Some((ino, _)) => (*ino, node::read(self, *ino)?),
            None => (claim(self, &mut m, false)?, vec![0u8; self.geo.inode_bytes as usize]),
        };
        let iseed = m.seed.map(|s| inode_seed(s, ino, &raw));
        let (root, leaf_block) = build(&r, leaf, bb, iseed)?;
        if let (Some(at), Some(b)) = (leaf, leaf_block) {
            write_at(self.dev_mut(), at * bb as u64, &b)?;
        }
        let sectors = (list.len() + leaf.is_some() as usize) as u64 * bb as u64 / 512;
        if old.is_some() {
            raw[0x28..0x64].copy_from_slice(&root);
            set_size(&mut raw, data.len() as u64, sectors);
        } else {
            raw =
                fresh(self.geo.inode_bytes, S_IFREG | 0o644, 1, data.len() as u64, &root, sectors);
        }
        node::write(self, &m, ino, &mut raw)?;
        self.dev_mut().flush()?;
        match old {
            Some((_, freeing)) => free_blocks(self, &mut m, &freeing)?,
            None => add(self, &mut m, (dino, &dir), name, ino, FT_FILE)?,
        }
        self.dev_mut().flush()?;
        save_sb(self, &mut m)?;
        self.dev_mut().flush()
    }

    /// Makes the directory `path`.
    pub fn mkdir(&mut self, path: &str) -> Result<(), FsError> {
        let mut m = load(self)?;
        let (dino, dir, name) = split(self, path)?;
        if find(self, &dir, name)?.is_some() {
            return Err(FsError::Exists);
        }
        let bb = self.geo.block_bytes as usize;
        let ino = claim(self, &mut m, true)?;
        let b = blocks(self, &mut m, 1)?[0];
        let iseed = m.seed.map(|s| inode_seed(s, ino, &[0u8; 0x68]));
        let mut block = first(bb, m.seed.is_some(), ino, dino);
        if let Some(s) = iseed {
            seal(&mut block, s);
        }
        write_at(self.dev_mut(), b * bb as u64, &block)?;
        let (root, _) = build(&runs(&[b]), None, bb, iseed)?;
        let mut raw =
            fresh(self.geo.inode_bytes, S_IFDIR | 0o755, 2, bb as u64, &root, bb as u64 / 512);
        node::write(self, &m, ino, &mut raw)?;
        self.dev_mut().flush()?;
        add(self, &mut m, (dino, &dir), name, ino, FT_DIR)?;
        node::add_links(self, &m, dino, 1)?;
        self.dev_mut().flush()?;
        save_sb(self, &mut m)?;
        self.dev_mut().flush()
    }
}
