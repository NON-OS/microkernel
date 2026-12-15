// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The disk of the market: vfs, in the folder only the market reaches.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::disk::{Disk, Done};

pub struct Vfs(u32);

impl Vfs {
    pub fn here() -> Self {
        Self(mk_getpid())
    }
}

impl Disk for Vfs {
    fn mkdir(&mut self, path: &[u8]) -> Done {
        vfs::mkdir(self.0, path)
    }
    fn unlink(&mut self, path: &[u8]) -> Done {
        vfs::unlink(self.0, path)
    }
    fn write_file(&mut self, path: &[u8], data: &[u8]) -> Done {
        vfs::write_file(self.0, path, data)
    }
    fn rename(&mut self, from: &[u8], to: &[u8]) -> Done {
        vfs::rename(self.0, from, to)
    }
    fn persist(&mut self, path: &[u8]) -> Done {
        vfs::persist(self.0, path)
    }
    fn exists(&mut self, path: &[u8]) -> Result<bool, &'static str> {
        vfs::lookup(self.0, path).map(|found| found.is_some())
    }
    fn read_file(&mut self, path: &[u8], cap: u32) -> Result<Vec<u8>, &'static str> {
        vfs::read_file(self.0, path, cap)
    }
}
