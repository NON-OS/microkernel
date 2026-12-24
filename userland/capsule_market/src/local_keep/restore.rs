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

//! What earlier boots kept, read back once vfs has loaded its store: the
//! trusted keys first, then each listing file, each put through the checks
//! a publish passes (store/state/restore.rs), then the trust applied. A file
//! refused is said on the log and skipped.

extern crate alloc;

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;
use nonos_marketplace_abi::limits::MAX_INDEX_BLOB;

use super::plain::KEYS_FILE_MAX;
use super::plain::{keys_read, listing_ids, listing_path, may_restore, KeysRead, KeysRefused};
use super::plain::{KEYS_PATH, PREFIX};
use crate::boot_index::say;
use crate::ingest::IngestError;
use crate::store::{NotKept, NotRestored, Store};
use crate::verify::Verifier;

/// False while vfs has not loaded its store, or did not answer, or did
/// not read the keys file, so the caller asks again.
pub fn restore<V: Verifier>(store: &mut Store, verifier: &V) -> bool {
    if !may_restore(vfs::store_settled()) {
        return false;
    }
    let pid = mk_getpid();
    let Some(keys) = read_keys(pid) else {
        return false;
    };
    if let Ok(paths) = vfs::list_paths(pid, PREFIX.as_bytes()) {
        listing_ids(&paths).into_iter().for_each(|id| restore_one(store, verifier, pid, id));
    }
    let kept = keys.len();
    if keys.into_iter().any(|key| store.trust(key).is_err()) {
        say(b"[MARKET] a kept trusted key was past the sixteen held\n");
    }
    // A key trusted this boot before the store was read is not in the file.
    if store.trusted_keys().len() > kept {
        super::save::save_keys(store.trusted_keys());
    }
    true
}

fn read_keys(pid: u32) -> Option<Vec<[u8; 32]>> {
    // One byte past the cap, so a longer file is refused, never cut.
    let cap = u32::try_from(KEYS_FILE_MAX).map_or(u32::MAX, |c| c.saturating_add(1));
    let why: &[u8] = match keys_read(vfs::read_file(pid, KEYS_PATH, cap)) {
        KeysRead::Keys(keys) => return Some(keys),
        KeysRead::Unread => return None,
        KeysRead::Refused(KeysRefused::Magic) => b"it is not a keys file",
        KeysRead::Refused(KeysRefused::Length) => b"it is not whole keys, or past sixteen",
        KeysRead::Refused(KeysRefused::Repeated) => b"it names a key twice",
    };
    say(&[b"[MARKET] the kept trusted keys were refused: ", why, b"\n"].concat());
    Some(Vec::new())
}

fn restore_one<V: Verifier>(store: &mut Store, verifier: &V, pid: u32, id: &str) {
    let Some(path) = listing_path(id) else { return };
    let cap = u32::try_from(MAX_INDEX_BLOB).map_or(u32::MAX, |c| c.saturating_add(1));
    let why: &[u8] = match vfs::read_file(pid, path.as_bytes(), cap) {
        Err(_) => b"it could not be read",
        Ok(blob) if blob.len() > MAX_INDEX_BLOB => b"it is past the index cap",
        Ok(blob) => match store.restore_local(verifier, id, &blob) {
            /* Published again this boot before the store was read. */
            Ok(()) | Err(NotRestored::NotKept(NotKept::Stale)) => return,
            Err(NotRestored::Refused(IngestError::SignatureRefused)) => {
                b"its signature did not verify"
            }
            Err(NotRestored::Refused(_)) => b"it is not a local index",
            Err(NotRestored::Misnamed) => b"it lists an id other than its file name",
            Err(NotRestored::NotKept(NotKept::Held)) => b"its id is held by another source",
            Err(NotRestored::NotKept(NotKept::Full)) => b"sixteen local listings are kept",
        },
    };
    let line = [b"[MARKET] the kept local listing ", id.as_bytes(), b" was refused: ", why, b"\n"];
    say(&line.concat());
}
