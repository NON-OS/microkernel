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

//! the checks of openat2 as they ship: struct open_how read and checked
//! (how.rs), and the name walked as its RESOLVE_ rules allow (check.rs,
//! walked.rs, rooted.rs), over the host guest. Only the open itself, which
//! reaches the store, is left out.

#[path = "../../../../../../capsule_linux/src/linux/file/calls/openat2/check.rs"]
mod check;
#[path = "../../../../../../capsule_linux/src/linux/file/calls/openat2/how.rs"]
mod how;
#[path = "../../../../../../capsule_linux/src/linux/file/calls/openat2/rooted.rs"]
mod rooted;
#[path = "../../../../../../capsule_linux/src/linux/file/calls/openat2/rules.rs"]
mod rules;
#[path = "../../../../../../capsule_linux/src/linux/file/calls/openat2/walked.rs"]
mod walked;

use alloc::vec::Vec;

use crate::linux::guest::Guest;

/// the answer of openat2 short of the open: the name to open, its flags and
/// its mode, or the errno the call fails with.
pub fn check(
    guest: &Guest,
    dirfd: u64,
    path_ptr: u64,
    how: u64,
    size: u64,
) -> Result<(Vec<u8>, u64, u64), i64> {
    check::check(guest, dirfd, path_ptr, how, size)
}
