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

//! The newest index age an install has taken, per suite or branch, kept in
//! the family records under `.floor/<key>` (NKA-2026-120).

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use crate::linux::file::family::records;
use crate::linux::install::index_age::{admit, decode, encode, raised};
use crate::linux::whole::{ask, whole};

const MARK: u32 = 8;

/// Whether an index of age `seen` may be taken for `key`. A mark that is
/// there but does not read whole refuses: it is never taken as no mark.
pub(in crate::linux::install) fn may_take(key: &str, seen: u64) -> bool {
    kept(key).is_some_and(|k| admit(k, seen))
}

/// Keep `seen` as `key` mark once its index is taken. The mark never
/// goes down; one that cannot be written leaves the old mark standing.
pub(in crate::linux::install) fn took(key: &str, seen: u64) {
    let (pid, at) = (mk_getpid(), at(key));
    let Some(k) = kept(key) else { return };
    super::program::make_records(pid);
    let _ = vfs::mkdir(pid, &dir());
    let _ = vfs::write_file(pid, &at, &encode(raised(k, seen)));
}

/// Some(None) when no mark is kept, Some(Some(age)) for one, None when one
/// is there and unreadable.
fn kept(key: &str) -> Option<Option<u64>> {
    let (pid, at) = (mk_getpid(), at(key));
    match vfs::read_file(pid, &at, ask(MARK)) {
        Ok(raw) => whole(raw, MARK).and_then(|b| decode(&b)).map(Some),
        Err(_) => vfs::stat(pid, &at).is_err().then_some(None),
    }
}

fn dir() -> Vec<u8> {
    [records(), b"/.floor"].concat()
}

fn at(key: &str) -> Vec<u8> {
    [dir().as_slice(), b"/", key.as_bytes()].concat()
}
