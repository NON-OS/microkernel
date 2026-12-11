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

//! `fchownat` and `fchown_ids`: ENOENT for a missing name, success for uid and gid 0 or -1,
//! and EPERM, logged, for any other owner.

/* chown and its forms: every file is that of root, and stays so. */

use nonos_libc::slice::bytes::debug_line;

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

use super::super::at::resolve_at;
use super::super::meta::stat;
use super::chown_rule::found;

const KEEP: u32 = u32::MAX;

pub(super) const AT_SYMLINK_NOFOLLOW: u64 = 0x100;

/* `fchownat`; `chown`, `lchown` and `fchown` are this at other bases. */
pub fn fchownat(guest: &Guest, dirfd: u64, path: u64, uid: u64, gid: u64) -> u64 {
    let at = match resolve_at(guest, dirfd, path) {
        Ok(at) => at,
        Err(e) => return errno::fail(e),
    };
    let full = super::super::walk::follow(guest, at, true);
    if !found(super::super::user::look(guest, &full), || stat::look(&full)) {
        return errno::fail(errno::ENOENT);
    }
    fchown_ids(uid, gid)
}

/* `fchown` on an open descriptor: only the project every file already has. */
pub fn fchown_ids(uid: u64, gid: u64) -> u64 {
    match [uid as u32, gid as u32].iter().all(|id| *id == 0 || *id == KEEP) {
        true => errno::ok(0),
        false => refused(b"[LINUX] refused chown: owners are not recorded\n"),
    }
}

pub(crate) fn refused(line: &[u8]) -> u64 {
    let _ = debug_line(line.as_ref());
    errno::fail(errno::EPERM)
}
