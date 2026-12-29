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

//! The running system's vfs as the source of what an install carries, read
//! through the same client every desktop app reads its files with.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_disk::CarrySource;
use nonos_libc::mk_getpid;

pub struct VfsSource {
    pid: u32,
    /// Per folder, the names below it the boot disk holds as they are now
    /// (OP_STORE_KEPT); asked once a folder, an empty set when vfs refused.
    laid: BTreeMap<String, Vec<Vec<u8>>>,
}

impl VfsSource {
    pub fn new() -> VfsSource {
        VfsSource { pid: mk_getpid(), laid: BTreeMap::new() }
    }
}

impl CarrySource for VfsSource {
    fn list(&mut self, prefix: &str) -> Vec<String> {
        vfs::list_paths(self.pid, prefix.as_bytes()).unwrap_or_default()
    }

    /// Sized first, so a file that changed between the size and the read
    /// is not carried half; read one byte past, so one that grew is not
    /// carried cut either.
    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        let (size, is_dir) = vfs::stat(self.pid, path.as_bytes()).ok()?;
        let size = u32::try_from(size).ok().filter(|_| !is_dir)?;
        let data = vfs::read_file(self.pid, path.as_bytes(), size.checked_add(1)?).ok()?;
        (data.len() == size as usize).then_some(data)
    }

    /// The stick holds a record of the file with the bytes in memory: vfs
    /// answers Same for it among the children of its folder.
    fn as_laid(&mut self, path: &str) -> bool {
        let Some((dir, name)) = path.rsplit_once('/') else { return false };
        let pid = self.pid;
        let same = self.laid.entry(String::from(dir)).or_insert_with(|| {
            let kept = vfs::kept_in(pid, dir.as_bytes()).unwrap_or_default();
            kept.into_iter().filter(|(_, how)| *how == vfs::KeptAs::Same).map(|(n, _)| n).collect()
        });
        same.iter().any(|n| n.as_slice() == name.as_bytes())
    }
}
