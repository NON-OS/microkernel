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

//! A mounted ext4 volume: the sector source and the geometry its superblock
//! gave. Names are matched exactly, since ext4 keeps case.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::dir::{names, Entry};
use super::file;
use super::inode::{self, Inode};
use super::super_block::{self, Geometry};
use crate::{read_at, FsError, Sectors};

const ROOT: u32 = 2;
/// A directory larger than this is refused rather than read into memory.
const MOST_DIR: u64 = 64 << 20;

pub struct Ext4<S: Sectors> {
    dev: S,
    pub(super) geo: Geometry,
}

impl<S: Sectors> Ext4<S> {
    pub fn mount(mut dev: S) -> Result<Ext4<S>, FsError> {
        let geo = super_block::read(&mut dev)?;
        Ok(Ext4 { dev, geo })
    }

    pub fn geometry(&self) -> Geometry {
        self.geo
    }

    /// The volume name, 16 bytes at 120 in the superblock, or None.
    pub fn label(&mut self) -> Option<String> {
        let mut name = [0u8; 16];
        read_at(&mut self.dev, 1024 + 120, &mut name).ok()?;
        crate::label::from_utf8(&name)
    }

    pub fn stat(&mut self, path: &str) -> Result<Entry, FsError> {
        let (ino, node) = self.resolve(path)?;
        let name = path.rsplit('/').find(|p| !p.is_empty()).unwrap_or("").into();
        Ok(Entry { name, dir: node.is_dir(), ino, size: node.size })
    }

    pub fn list(&mut self, path: &str) -> Result<Vec<Entry>, FsError> {
        let (_, dir) = self.resolve(path)?;
        if !dir.is_dir() {
            return Err(FsError::NotDir);
        }
        let mut out = Vec::new();
        for (name, ino) in self.names(&dir)? {
            let node = inode::read(self, ino)?;
            out.push(Entry { name, dir: node.is_dir(), ino, size: node.size });
        }
        Ok(out)
    }

    /// Bytes of the file at `path` from `offset` into `out`; how many.
    pub fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FsError> {
        let (_, node) = self.resolve(path)?;
        if node.is_dir() {
            return Err(FsError::IsDir);
        }
        if !node.is_file() {
            return Err(FsError::Refused("an ext4 link, device or pipe"));
        }
        file::read(self, &node, offset, out)
    }

    pub(super) fn resolve(&mut self, path: &str) -> Result<(u32, Inode), FsError> {
        let mut at = (ROOT, inode::read(self, ROOT)?);
        for part in path.split('/').filter(|p| !p.is_empty()) {
            if !at.1.is_dir() {
                return Err(FsError::NotDir);
            }
            let found = self.names(&at.1)?.into_iter().find(|(n, _)| n == part);
            let ino = found.ok_or(FsError::NotFound)?.1;
            at = (ino, inode::read(self, ino)?);
        }
        Ok(at)
    }

    fn names(&mut self, dir: &Inode) -> Result<Vec<(String, u32)>, FsError> {
        if dir.size > MOST_DIR {
            return Err(FsError::Corrupt("directory past 64 MiB"));
        }
        let mut bytes = vec![0u8; dir.size as usize];
        file::read(self, dir, 0, &mut bytes)?;
        names(&bytes, self.geo.block_bytes as usize, dir.seed)
    }

    pub(super) fn dev_mut(&mut self) -> &mut S {
        &mut self.dev
    }

    pub(super) fn bytes(&mut self, offset: u64, out: &mut [u8]) -> Result<(), FsError> {
        read_at(&mut self.dev, offset, out)
    }
}
