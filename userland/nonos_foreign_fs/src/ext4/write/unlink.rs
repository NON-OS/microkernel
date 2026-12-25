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

//! A name removed from an ext4 volume: the name first, so a cut leaves the
//! file whole or unreached, then the inode marked deleted, its blocks and
//! itself freed, and the parent link count when a directory goes.

use alloc::vec;

use super::super::inode;
use super::super::volume::Ext4;
use super::blocks::free_blocks;
use super::dirent::remove;
use super::dirs::find;
use super::inodes::release;
use super::meta::{load, save_sb};
use super::node::{self, links, set_links};
use super::steps::{held, owned, split};
use super::tail::{has_tail, seal};
use crate::le::u32_at;
use crate::{write_at, FsError, SectorsMut};

impl<S: SectorsMut> Ext4<S> {
    /// Removes the file or empty directory at `path`: its name first, then
    /// its inode and blocks.
    pub fn remove(&mut self, path: &str) -> Result<(), FsError> {
        let mut m = load(self)?;
        let (dino, dir, name) = split(self, path)?;
        let (ino, _) = find(self, &dir, name)?.ok_or(FsError::NotFound)?;
        let n = inode::read(self, ino)?;
        if n.is_dir() && !self.list(path)?.is_empty() {
            return Err(FsError::NotEmpty);
        }
        let freeing = owned(self, &n)?;
        let bb = self.geo.block_bytes as usize;
        for b in held(self, &dir)? {
            let mut block = vec![0u8; bb];
            self.bytes(b * bb as u64, &mut block)?;
            let sealed = m.seed.is_some() && has_tail(&block);
            if remove(&mut block, sealed, name)?.is_some() {
                if let (true, Some(s)) = (sealed, dir.seed) {
                    seal(&mut block, s);
                }
                write_at(self.dev_mut(), b * bb as u64, &block)?;
                break;
            }
        }
        self.dev_mut().flush()?;
        let mut raw = node::read(self, ino)?;
        let left = if n.is_dir() { 0 } else { links(&raw).saturating_sub(1) };
        set_links(&mut raw, left);
        if left == 0 {
            // A deletion time below the inode count reads as a link in the
            // orphan list; with no clock, the last write time of the volume
            // stands in, never less than that count.
            let dtime = u32_at(&m.sb, 0x30).max(u32_at(&m.sb, 0));
            raw[0x14..0x18].copy_from_slice(&dtime.to_le_bytes());
        }
        node::write(self, &m, ino, &mut raw)?;
        if left == 0 {
            free_blocks(self, &mut m, &freeing)?;
            release(self, &mut m, ino, n.is_dir())?;
        }
        if n.is_dir() {
            node::add_links(self, &m, dino, -1)?;
        }
        self.dev_mut().flush()?;
        save_sb(self, &mut m)?;
        self.dev_mut().flush()
    }
}
