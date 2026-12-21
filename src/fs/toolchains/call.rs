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

//! `MkToolchainList(index, out)`: the name, root and body length of the
//! bundle at `index`, for a caller that may read the bundles.

use super::list::listed;
use super::marks::reader;
use super::rule::{entry, ENTRY_LEN};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_IO, ERRNO_NOENT, ERRNO_PERM};
use crate::usercopy::copy_to_user;

/// 0 with `ENTRY_LEN` bytes at `out`; ENOENT past the last bundle; EPERM to
/// any other caller; EIO while no disk is kept or the list cannot be read.
pub fn sys_toolchain_list(index: u64, out: u64) -> i64 {
    let Some(pid) = crate::process::current_pid() else {
        return ERRNO_PERM;
    };
    if !reader(crate::hardware::broker::holder_of(pid)) {
        return ERRNO_PERM;
    }
    let Ok(bundles) = listed() else {
        return ERRNO_IO;
    };
    let Some(placed) = usize::try_from(index).ok().and_then(|i| bundles.get(i)) else {
        return ERRNO_NOENT;
    };
    let r = &placed.record;
    let answer: [u8; ENTRY_LEN] = entry(r.name.as_str(), &r.root, r.body_len);
    match copy_to_user(out, &answer) {
        Ok(()) => 0,
        Err(_) => ERRNO_FAULT,
    }
}
