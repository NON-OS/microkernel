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

//! `fallocate` as tmpfs answers it: EINVAL for a negative offset or empty length,
//! EOPNOTSUPP for PUNCH_HOLE without KEEP_SIZE or unknown modes, memfds sent to memfd.rs.

/* fallocate, as tmpfs answers it. */

use crate::linux::abi::errno;
use crate::linux::guest::{Guest, Kind};

use super::allocate::allocate;

pub(super) const KEEP_SIZE: u64 = 0x01;

pub(super) const PUNCH_HOLE: u64 = 0x02;

/* FALLOC_FL_SUPPORTED_MASK: every mode bit Linux knows. */
const KNOWN: u64 = 0x7f;

/*
 * As the tmpfs of Linux does it, since the writable directories of the family are
 * its tmpfs mounts: mode 0 makes the file at least `at + len` long, the new
 * bytes zero; KEEP_SIZE alone has nothing to allocate; PUNCH_HOLE with
 * KEEP_SIZE zeroes the range. tmpfs refuses every other mode.
 */
pub fn fallocate(guest: &mut Guest, fd: u64, mode: u64, at: u64, len: u64) -> u64 {
    if (at as i64) < 0 || (len as i64) <= 0 {
        return errno::fail(errno::EINVAL);
    }
    if mode & !KNOWN != 0 {
        return errno::fail(errno::EOPNOTSUPP);
    }
    /* The vfs_fallocate of Linux: a hole may only be punched inside the size. */
    if mode & PUNCH_HOLE != 0 && mode & KEEP_SIZE == 0 {
        return errno::fail(errno::EOPNOTSUPP);
    }
    let Some(entry) = guest.fds.get(fd as usize).filter(|f| f.is_open()) else {
        return errno::fail(errno::EBADF);
    };
    match entry.kind {
        Kind::Pipe => return errno::fail(errno::ESPIPE),
        Kind::File if !entry.writable => return errno::fail(errno::EBADF),
        /* The broker reserves no space ahead: the posix_fallocate of glibc then writes it. */
        Kind::File if super::super::super::user::owns_fd(entry).is_some() => {
            return errno::fail(errno::EOPNOTSUPP)
        }
        Kind::File if !super::super::super::synth::owns(&entry.path) => {}
        Kind::Memfd => return super::memfd::memfd(guest, fd, mode, at, len),
        _ => return errno::fail(errno::ENODEV),
    }
    if mode & !(KEEP_SIZE | PUNCH_HOLE) != 0 {
        return errno::fail(errno::EOPNOTSUPP);
    }
    let (path, size) = (entry.path.clone(), entry.size);
    allocate(guest, fd, mode, (at, len), (&path, size))
}
