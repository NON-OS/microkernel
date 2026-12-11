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

//! `pidfd_open`: a pidfd for any process of the family, not only a child a
//! clone made, read and waited on as CLONE_PIDFD are.

use super::open_rule::admit;
use crate::linux::abi::errno;
use crate::linux::file::install;
use crate::linux::guest::{Fd, Guest, Kind};

/// pidfd_open(pid, flags), `pid` already the kernel number and the family
/// finding for it lent in `pidfd_found`. Close-on-exec, as Linux opens it.
pub fn open(guest: &mut Guest, a: [u64; 6]) -> u64 {
    let (nonblock, ended) = match admit(a[0] as i32, a[1] as u32, guest.pidfd_found) {
        Ok(verdict) => verdict,
        Err(e) => return errno::fail(e),
    };
    let mut fd = Fd::empty(Kind::Pidfd);
    fd.handle = a[0] as u32;
    fd.cloexec = true;
    fd.nonblock = nonblock;
    fd.ended = ended;
    match install(guest, fd) {
        Some(n) => errno::ok(n),
        None => errno::fail(errno::EMFILE),
    }
}
