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

//! The calls of the store for paths and handles under /pkg, answered by the
//! mount in the terms of the store. Nothing here writes: the handlers refuse
//! a write intent under /pkg first (path/is_read_only.rs).

use alloc::vec::Vec;

use nonos_pkg_drive::mount::{MountError, Whence};

use super::{Pkg, FD_BASE, ROOT};
use crate::store::{SeekWhence, StoreError};

fn err(e: MountError) -> StoreError {
    match e {
        MountError::NotFound => StoreError::NotFound,
        MountError::IsDir => StoreError::IsDir,
        MountError::BadHandle => StoreError::BadFd,
        MountError::Full => StoreError::Full,
        MountError::Invalid | MountError::Drive(_) => StoreError::Inval,
    }
}

impl Pkg {
    pub fn open(&self, rel: &str, owner: u32) -> Result<u32, StoreError> {
        let mut st = self.state.borrow_mut();
        let m = st.mounted().ok_or(StoreError::NotFound)?;
        m.open(rel, owner).map(|h| FD_BASE + h).map_err(err)
    }

    pub fn read(&self, fd: u32, owner: u32, max: usize) -> Result<Vec<u8>, StoreError> {
        let mut st = self.state.borrow_mut();
        let m = st.mounted().ok_or(StoreError::BadFd)?;
        m.read(fd - FD_BASE, owner, max).map_err(err)
    }

    pub fn seek(
        &self,
        fd: u32,
        owner: u32,
        whence: SeekWhence,
        off: i64,
    ) -> Result<u64, StoreError> {
        let w = match whence {
            SeekWhence::Set => Whence::Set,
            SeekWhence::Cur => Whence::Cur,
            SeekWhence::End => Whence::End,
        };
        let mut st = self.state.borrow_mut();
        let m = st.mounted().ok_or(StoreError::BadFd)?;
        m.seek(fd - FD_BASE, owner, w, off).map_err(err)
    }

    pub fn close(&self, fd: u32, owner: u32) -> Result<(), StoreError> {
        let mut st = self.state.borrow_mut();
        let m = st.mounted().ok_or(StoreError::BadFd)?;
        m.close(fd - FD_BASE, owner).map_err(err)
    }

    /// (size, is_dir, mtime, mode), as Store::stat answers; the drive keeps
    /// no times, so they are 0.
    pub fn stat(&self, rel: &str) -> Result<(u64, bool, u64, u16), StoreError> {
        let mut st = self.state.borrow_mut();
        let m = st.mounted().ok_or(StoreError::NotFound)?;
        m.stat(rel).map(|s| (s.size, s.is_dir, 0, s.mode)).map_err(err)
    }

    /// The listing under a directory of the drive, in the form of Store::list.
    pub fn list(&self, rel: &str, max_bytes: usize) -> Vec<u8> {
        self.state.borrow_mut().mounted().map(|m| m.list(rel, ROOT, max_bytes)).unwrap_or_default()
    }

    /// Each path below a directory of the drive, relative to it, and whether
    /// it is a directory. A path that is not UTF-8 names no child.
    pub fn each_below(&self, rel: &str, mut f: impl FnMut(&str, bool)) {
        if let Some(m) = self.state.borrow_mut().mounted() {
            m.each_below(rel, |p, dir| core::str::from_utf8(p).map_or((), |p| f(p, dir)));
        }
    }

    /// Whether the drive is mounted: /pkg then shows in the listing of its parent.
    pub fn present(&self) -> bool {
        self.state.borrow_mut().mounted().is_some()
    }

    pub fn close_ended(&self, alive: impl Fn(u32) -> bool) -> usize {
        self.state.borrow_mut().mount.as_mut().map_or(0, |m| m.close_ended(alive))
    }
}
