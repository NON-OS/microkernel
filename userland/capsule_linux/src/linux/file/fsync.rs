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
//! Getting a descriptor buffered bytes onto the store.

use crate::linux::abi::errno;
use crate::linux::guest::{Fd, Guest, Kind};

/*
 * fsync and fdatasync: the store keeps no metadata apart from the bytes,
 * so the two are one.
 */
pub fn fsync(guest: &Guest, fd: u64) -> u64 {
    let Some(entry) = guest.fds.get(fd as usize).filter(|f| f.is_open()) else {
        return errno::fail(errno::EBADF);
    };
    /* Linux answers EINVAL for what cannot be synced: a pipe, a socket. */
    if !matches!(entry.kind, Kind::File | Kind::Dir) {
        return errno::fail(errno::EINVAL);
    }
    flush(entry)
}

/*
 * sync_file_range: EBADF, then the range, then ESPIPE for what is not a
 * file or directory. A store write is of the whole file, which holds the
 * range asked for.
 */
pub fn sync_file_range(guest: &Guest, fd: u64, offset: u64, nbytes: u64, flags: u64) -> u64 {
    let Some(entry) = guest.fds.get(fd as usize).filter(|f| f.is_open()) else {
        return errno::fail(errno::EBADF);
    };
    let Some(write) = super::sync_range::writes(offset, nbytes, flags) else {
        return errno::fail(errno::EINVAL);
    };
    match entry.kind {
        Kind::File | Kind::Dir if write => flush(entry),
        Kind::File | Kind::Dir => errno::ok(0),
        _ => errno::fail(errno::ESPIPE),
    }
}

fn flush(entry: &Fd) -> u64 {
    if let Some(done) = super::user::fsync(entry) {
        return done;
    }
    // A folder's fsync makes its removes and renames durable, in a kept
    // home as on Linux.
    if entry.kind == Kind::Dir {
        return match crate::linux::keep::synced(None, &[]) {
            Ok(()) => errno::ok(0),
            Err(e) => errno::fail(e),
        };
    }
    if super::synth::owns(&entry.path) {
        return errno::ok(0);
    }
    match sync_path(&entry.path) {
        Ok(()) => errno::ok(0),
        Err(e) => errno::fail(e),
    }
}

/*
 * The copy of one file to the store, with what its shared maps changed: fsync
 * and those of fdatasync, and msync for each file a span maps.
 */
pub(super) fn sync_path(path: &[u8]) -> Result<(), i64> {
    super::cache::flush(path, true)
}

/* sync(2) cannot fail; syncfs answers its errors, and EBADF for a bad fd. */
pub fn sync() -> u64 {
    let _ = super::cache::flush_all();
    errno::ok(0)
}

pub fn syncfs(guest: &Guest, fd: u64) -> u64 {
    if !guest.fds.get(fd as usize).is_some_and(|f| f.is_open()) {
        return errno::fail(errno::EBADF);
    }
    match super::cache::flush_all() {
        Ok(()) => errno::ok(0),
        Err(e) => errno::fail(e),
    }
}
