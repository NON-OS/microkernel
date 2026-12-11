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

//! A character device stat mode, S_IFCHR 0666, and `rdev`, Linux st_rdev encoding of
//! the device major and minor numbers.

/*
 * What stat, fstat and statx say about a character device: S_IFCHR with
 * read and write for everyone, as the devtmpfs of Linux makes them, and the
 * device major and minor numbers.
 */

use super::dev::numbers;

pub const MODE: u32 = 0o020666;

/* The st_rdev of Linux for the device: the low byte of the minor, the major, the rest. */
pub fn rdev(dev: u32) -> Option<u64> {
    let (major, minor) = numbers(dev)?;
    Some((minor & 0xff) | ((major & 0xfff) << 8) | ((minor & !0xff) << 12))
}
