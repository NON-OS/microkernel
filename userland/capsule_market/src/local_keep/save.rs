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

//! Writing what the person published and trusted to the disk. A file kept
//! from an earlier boot belongs to no process, and only its owner may persist
//! a file, so each is written afresh: unlinked, written, then persisted. A
//! write that fails is said on the log, and whether the keys were kept goes
//! back to the caller, who tells the person.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::plain::{encode_keys, listing_path, DIR, KEYS_PATH};
use crate::boot_index::say;

/// Keep `blob`, the index of `id` as it was published, for the next boot;
/// whether it reached the disk.
pub fn save_listing(id: &str, blob: &[u8]) -> bool {
    match listing_path(id) {
        Some(path) => keep(path.as_bytes(), blob, b"a local listing"),
        None => {
            say(b"[MARKET] a local listing id is not a safe file name; kept this boot only\n");
            false
        }
    }
}

/// Keep the list of trusted keys for the next boot; whether it was kept.
pub fn save_keys(keys: &[[u8; 32]]) -> bool {
    keep(KEYS_PATH, &encode_keys(keys), b"the trusted developer keys")
}

fn keep(path: &[u8], data: &[u8], what: &[u8]) -> bool {
    let pid = mk_getpid();
    let _ = vfs::mkdir(pid, DIR);
    let _ = vfs::unlink(pid, path);
    let Err(why) = vfs::write_file(pid, path, data).and_then(|()| vfs::persist(pid, path)) else {
        return true;
    };
    say(&[b"[MARKET] ", what, b" not written to disk: ", why.as_bytes(), b"\n"].concat());
    false
}
