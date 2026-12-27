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

//! The family's home: /home and /root when its policy grants FILES_HOME,
//! kept under a root its listing names (app/home_key.rs) instead of the
//! run's random id, so the next run of the same app finds it. It lives in
//! the store's memory, outside /linux and /linux-private, and lasts the
//! boot; nothing of it reaches a disk.

use alloc::vec::Vec;
use core::cell::RefCell;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::home_rule::{make, take_away, Store, There};

pub const HOMES: &[u8] = b"/linux-home";

struct Key(RefCell<Option<[u8; 32]>>);

// SAFETY: only the serve loop resolves a path; a guest only traps into it.
unsafe impl Sync for Key {}

static KEY: Key = Key(RefCell::new(None));

/// The store root of the home `key` names: its first 128 bits, so a guest
/// path under it keeps most of the store's 255 bytes.
fn root_of(key: &[u8; 32]) -> Vec<u8> {
    let mut out = [HOMES, b"/"].concat();
    out.extend(key[..16].iter().flat_map(|b| alloc::format!("{b:02x}").into_bytes()));
    out
}

/// This family's home root, once one is open.
pub fn root() -> Option<Vec<u8>> {
    KEY.0.borrow().as_ref().map(root_of)
}

/// The store of the homes, as the rule over it asks (home_rule.rs).
struct Vfs(u32);

impl Store for Vfs {
    fn mkdir(&mut self, dir: &[u8]) -> bool {
        vfs::mkdir(self.0, dir).is_ok()
    }
    fn there(&mut self, path: &[u8]) -> There {
        match vfs::lookup(self.0, path) {
            Ok(Some((_, true))) => There::Folder,
            Ok(Some((_, false))) => There::File,
            Ok(None) => There::Missing,
            Err(_) => There::Unknown,
        }
    }
    fn remove(&mut self, dir: &[u8]) {
        let _ = vfs::rmdir(self.0, dir, true);
    }
}

/// The home `key` names, made if it is not there, with /home and /root in
/// it. False when any of them is not a folder afterwards, and the guest
/// must not start.
pub fn open(key: [u8; 32]) -> bool {
    if !make(&mut Vfs(mk_getpid()), HOMES, &root_of(&key)) {
        return false;
    }
    *KEY.0.borrow_mut() = Some(key);
    true
}

/// The home `key` names, and everything in it, gone; true when none is left.
pub fn erase(key: &[u8; 32]) -> bool {
    take_away(&mut Vfs(mk_getpid()), &root_of(key))
}
