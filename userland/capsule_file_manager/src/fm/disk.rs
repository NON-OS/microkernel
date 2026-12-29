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

//! The store calls Files writes with, behind one trait: the window hands
//! each write path the vfs, and a host proof hands it a disk of its own
//! that fills or serves a tree read only (files_screen_proofs, disk.rs).

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;

/// A store call's answer: done, or the vfs client's words for why not.
pub type Said = Result<(), &'static str>;

/// The writes Files makes, as the vfs client names them.
pub trait Disk {
    /// Make `path` holding `data` only where nothing is: false when the name
    /// is taken. A write that fails leaves no file (vfs `write_new`).
    fn write_new(&mut self, path: &[u8], data: &[u8]) -> Result<bool, &'static str>;
    fn mkdir_one(&mut self, path: &[u8]) -> Said;
    fn rename(&mut self, old: &[u8], new: &[u8]) -> Said;
    fn copy(&mut self, src: &[u8], dst: &[u8], recursive: bool) -> Said;
    fn unlink(&mut self, path: &[u8]) -> Said;
    fn rmdir(&mut self, path: &[u8], recursive: bool) -> Said;
    fn chmod(&mut self, path: &[u8], mode: u16) -> Said;
    /// The copy the disk keeps of the file at `path`, made or made again
    /// from what is in memory, whole or not at all.
    fn keep(&mut self, path: &[u8]) -> Said;
    /// The copy the disk keeps of the file at `path` taken off it.
    fn forget(&mut self, path: &[u8]) -> Said;
    /// Every file below the folder `dir`, by its whole path.
    fn files_below(&mut self, dir: &[u8]) -> Result<Vec<Vec<u8>>, &'static str>;
    /// The files of the folder `dir` the disk keeps, by name, and how.
    fn kept_in(&mut self, dir: &[u8]) -> Result<Vec<(Vec<u8>, vfs::KeptAs)>, &'static str>;
}

/// The vfs, asked for the process `0`.
pub struct Vfs(pub u32);

impl Disk for Vfs {
    fn write_new(&mut self, path: &[u8], data: &[u8]) -> Result<bool, &'static str> {
        vfs::write_new(self.0, path, data)
    }
    fn mkdir_one(&mut self, path: &[u8]) -> Said {
        vfs::mkdir_one(self.0, path)
    }
    fn rename(&mut self, old: &[u8], new: &[u8]) -> Said {
        vfs::rename(self.0, old, new)
    }
    fn copy(&mut self, src: &[u8], dst: &[u8], recursive: bool) -> Said {
        vfs::copy(self.0, src, dst, recursive)
    }
    fn unlink(&mut self, path: &[u8]) -> Said {
        vfs::unlink(self.0, path)
    }
    fn rmdir(&mut self, path: &[u8], recursive: bool) -> Said {
        vfs::rmdir(self.0, path, recursive)
    }
    fn chmod(&mut self, path: &[u8], mode: u16) -> Said {
        vfs::chmod(self.0, path, mode)
    }
    fn keep(&mut self, path: &[u8]) -> Said {
        vfs::persist(self.0, path)
    }
    fn forget(&mut self, path: &[u8]) -> Said {
        vfs::forget(self.0, path)
    }
    fn files_below(&mut self, dir: &[u8]) -> Result<Vec<Vec<u8>>, &'static str> {
        let mut prefix = dir.to_vec();
        if !prefix.ends_with(b"/") {
            prefix.push(b'/');
        }
        let mut out = Vec::new();
        for path in vfs::list_paths(self.0, &prefix)? {
            if let Ok(Some((_, false))) = vfs::lookup(self.0, path.as_bytes()) {
                out.push(path.into_bytes());
            }
        }
        Ok(out)
    }
    fn kept_in(&mut self, dir: &[u8]) -> Result<Vec<(Vec<u8>, vfs::KeptAs)>, &'static str> {
        vfs::kept_in(self.0, dir)
    }
}

/// Put `data` at `path` whole. It is written beside the file first and
/// moved over it once all of it is down, so a disk that fills or refuses
/// the write leaves the file as it was and nothing beside it.
pub fn replace(disk: &mut impl Disk, path: &[u8], data: &[u8]) -> Said {
    let mut staged = Vec::with_capacity(path.len() + 4);
    staged.extend_from_slice(path);
    staged.extend_from_slice(b".new");
    // One a save that stopped short left, which holds nothing of use.
    let _ = disk.unlink(&staged);
    if !disk.write_new(&staged, data)? {
        return Err("already exists");
    }
    disk.rename(&staged, path).inspect_err(|_| {
        let _ = disk.unlink(&staged);
    })
}
