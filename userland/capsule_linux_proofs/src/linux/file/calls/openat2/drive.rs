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

//! The way in to the checks of the openat2 for the fuzz target: check.rs
//! entry is visible only inside openat2, so this child of it hands it on.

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
    super::check::check(guest, dirfd, path_ptr, how, size)
}
