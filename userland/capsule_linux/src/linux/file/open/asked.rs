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

//! `asked`: the flags of the openat normalised and checked first, as do_sys_open does, then the name
//! read and made absolute against `dirfd`.

/* What an openat asks for, short of the open itself. */

use alloc::vec::Vec;

use crate::linux::guest::Guest;

use super::super::{at, path};
use super::build_flags::{open_how_flags, refused};

/*
 * The name `path_ptr` points at, made absolute against `dirfd`, and the
 * flags to open it with; or the errno the call fails with. The flags are
 * taken first, as the do_sys_open of Linux takes them before it reads the name.
 */
pub fn asked(guest: &Guest, dirfd: u64, path_ptr: u64, flags: u64) -> Result<(Vec<u8>, u64), i64> {
    let flags = open_how_flags(flags);
    if let Some(e) = refused(flags) {
        return Err(e);
    }
    let name = path::name_of(guest, path_ptr)?;
    let named = at::named_at(guest, dirfd, &name)?;
    Ok((named, flags))
}
