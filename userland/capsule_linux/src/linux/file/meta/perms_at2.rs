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
//! `fchmodat2`: fchmodat with flags. A symbolic link keeps no mode of its
//! own, so naming one with AT_SYMLINK_NOFOLLOW is EOPNOTSUPP, as Linux
//! answers on its file systems.

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

use super::super::flags::{self, AT_FDCWD};
use super::super::{at, path};
use super::perms::{fchmod, fchmodat, named};
use super::perms_target::{target, Refusal, Target};
use super::query::is_link;

pub fn fchmodat2(guest: &Guest, dirfd: u64, path_ptr: u64, mode: u64, flags: u64) -> u64 {
    let name = match path::path_of(guest, path_ptr) {
        Ok(name) => name,
        Err(e) => return errno::fail(e),
    };
    match target(flags, name.is_empty()) {
        Err(Refusal::Invalid) => errno::fail(errno::EINVAL),
        Err(Refusal::Missing) => errno::fail(errno::ENOENT),
        Ok(Target::Descriptor) if flags::dirfd(dirfd) == AT_FDCWD => {
            named(guest, guest.cwd.clone(), mode)
        }
        Ok(Target::Descriptor) => fchmod(guest, flags::dirfd(dirfd), mode),
        Ok(Target::Named { follow: true }) => fchmodat(guest, dirfd, path_ptr, mode),
        Ok(Target::Named { follow: false }) => {
            match at::named_at(guest, flags::dirfd(dirfd), &name) {
                Ok(full) if is_link(guest, &full) => errno::fail(errno::EOPNOTSUPP),
                Ok(_) => fchmodat(guest, dirfd, path_ptr, mode),
                Err(e) => errno::fail(e),
            }
        }
    }
}
