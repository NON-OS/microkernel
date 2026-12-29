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

//! The verifier's blob on disk: `/nonos/lock/record`, written by the shell
//! alone, only on a boot that keeps what is written. It is the record the
//! keyring sealed (or, with no TPM, the record itself); it never holds the
//! passphrase.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_app_skeleton::clients::vfs::ReadFailed;
use nonos_libc::{mk_getpid, mk_keeping};
use nonos_lock::blob::BLOB_MAX;

use crate::state::lock::disk::{says, Disk, Read, Store};

const DIRS: [&[u8]; 2] = [b"/nonos", b"/nonos/lock"];
const PATH: &[u8] = b"/nonos/lock/record";

/// What the disk says of the record, and its blob when it was read
/// (state/lock/disk.rs says when an absent record is believed).
pub(super) fn read() -> (Disk, Option<Vec<u8>>) {
    let (read, blob) = match vfs::read_file_why(mk_getpid(), PATH, BLOB_MAX as u32, 0) {
        Ok(bytes) if !bytes.is_empty() && bytes.len() <= BLOB_MAX => {
            (Read::Record { usable: true }, Some(bytes))
        }
        Ok(_) => (Read::Record { usable: false }, None),
        Err(ReadFailed::Absent) => (Read::Absent, None),
        Err(_) => (Read::Failed, None),
    };
    let store = crate::vfs_client::store_answer().map(|(code, settled, early)| Store {
        code,
        settled,
        early,
    });
    (says(read, store, mk_keeping()), blob)
}

/// Where a new blob is written and kept before it takes the record's place.
const NEXT: &[u8] = b"/nonos/lock/record.new";

/// Write `blob` and persist it. It is written whole beside the record, kept,
/// and moved over it in one step, so a cut at any point leaves the old
/// record or the new one, and with each the homes' seal it carries. False
/// when this boot keeps nothing or the store did not take it; the tick
/// tries again.
pub(super) fn write(blob: &[u8]) -> bool {
    if !mk_keeping() {
        return false;
    }
    let pid = mk_getpid();
    for dir in DIRS {
        let _ = vfs::mkdir(pid, dir);
    }
    let _ = vfs::unlink(pid, NEXT);
    vfs::write_file(pid, NEXT, blob).is_ok()
        && vfs::persist(pid, NEXT).is_ok()
        && crate::vfs_client::replace(NEXT, PATH).is_ok()
        && vfs::persist(pid, PATH).is_ok()
}
