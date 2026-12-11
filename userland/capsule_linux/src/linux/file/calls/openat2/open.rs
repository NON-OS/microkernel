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

//! `openat2`: opens the name `check` approved and marks it close-on-exec on O_CLOEXEC.

/* the entry of the openat2. */

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

use super::super::super::flags::O_CLOEXEC;
use super::check::check;

pub fn openat2(guest: &mut Guest, dirfd: u64, path_ptr: u64, how: u64, size: u64) -> u64 {
    match check(guest, dirfd, path_ptr, how, size) {
        Ok((named, flags, mode)) => {
            let got = super::super::super::open::open_named(guest, named, flags, mode);
            super::super::super::open::mark(guest, got, flags & O_CLOEXEC != 0);
            got
        }
        Err(e) => errno::fail(e),
    }
}
