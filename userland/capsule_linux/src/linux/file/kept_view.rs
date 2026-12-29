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

//! The whole of a kept home as its program sees it, path to bytes, for a
//! snapshot (keep/keeper.rs): what the store holds under the home's own
//! root, with the copies the family holds over it.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::held::held_copies;
use super::private::{home_root, in_home};
use super::resolve::key;

/// The most a kept home holds, which a snapshot reads whole.
const READ_MAX: u32 = 64 << 20;

/// The home's files by the path the program names them with, or None when
/// no home is open or the store cannot be read.
pub fn home_files() -> Option<BTreeMap<Vec<u8>, Vec<u8>>> {
    let root = home_root()?;
    let mut out = BTreeMap::new();
    for stored in vfs::list_paths(mk_getpid(), &root).ok()? {
        let Some(visible) = stored.as_bytes().strip_prefix(&root[..]) else { continue };
        if !in_home(visible) {
            continue;
        }
        let at = key(visible);
        match super::store::stat(&at) {
            Ok((_, false)) => {
                let bytes = super::store::read(&at, READ_MAX).ok()?;
                out.insert(visible.to_vec(), bytes);
            }
            Ok((_, true)) => {}
            Err(_) => return None,
        }
    }
    for (path, bytes) in held_copies(in_home) {
        out.insert(path, bytes);
    }
    Some(out)
}
