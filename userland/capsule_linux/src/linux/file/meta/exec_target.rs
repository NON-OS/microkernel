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
//! The file an execveat runs, as an absolute name: its flags read as
//! fchmodat2 reads the same two (perms_target.rs), a final link under
//! AT_SYMLINK_NOFOLLOW ELOOP, and with AT_EMPTY_PATH the open file itself,
//! the fexecve form, where a directory or anything but a file is EACCES.

use alloc::vec::Vec;

use crate::linux::abi::errno;
use crate::linux::guest::{Guest, Kind};

use super::super::flags::{self, AT_FDCWD};
use super::super::{at, path};
use super::perms_target::{target, Refusal, Target};
use super::query::is_link;

pub fn exec_target(guest: &Guest, dirfd: u64, path_ptr: u64, flags: u64) -> Result<Vec<u8>, i64> {
    let name = path::path_of(guest, path_ptr)?;
    let dirfd = flags::dirfd(dirfd);
    match target(flags, name.is_empty()) {
        Err(Refusal::Invalid) => Err(errno::EINVAL),
        Err(Refusal::Missing) => Err(errno::ENOENT),
        Ok(Target::Descriptor) if dirfd == AT_FDCWD => Err(errno::EACCES),
        Ok(Target::Descriptor) => match guest.fds.get(dirfd as usize).filter(|f| f.is_open()) {
            Some(f) if f.kind == Kind::File => Ok(f.path.clone()),
            Some(_) => Err(errno::EACCES),
            None => Err(errno::EBADF),
        },
        Ok(Target::Named { follow }) => match at::named_at(guest, dirfd, &name)? {
            full if !follow && is_link(guest, &full) => Err(errno::ELOOP),
            full => Ok(full),
        },
    }
}
