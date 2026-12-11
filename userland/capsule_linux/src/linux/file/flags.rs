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

//! x86_64 open flags, AT_FDCWD, `dirfd` reading only the low 32 bits, and the
//! `writes` and `wants_read` access mode tests.

/*
 * The open flags and the special directory descriptor, as Linux defines
 * them on x86_64. Transcribed, never chosen.
 */

pub const O_WRONLY: u64 = 0o1;
pub const O_RDWR: u64 = 0o2;
pub const O_CREAT: u64 = 0o100;
pub const O_EXCL: u64 = 0o200;
pub const O_TRUNC: u64 = 0o1000;
pub const O_APPEND: u64 = 0o2000;
pub const O_NONBLOCK: u64 = 0o4000;
pub const O_DIRECTORY: u64 = 0o200000;
pub const O_NOFOLLOW: u64 = 0o400000;
pub const O_CLOEXEC: u64 = 0o2000000;

/*
 * `openat` with this as the directory means "relative to the working
 * directory", which is the only relative form a static binary uses.
 */
pub const AT_FDCWD: u64 = (-100i64) as u64;

/*
 * A directory descriptor as the kernel reads it: an int, so only the low 32
 * bits count. A C program calling syscall() with an int leaves the high
 * half of the register undefined, and Linux never looks at it.
 */
pub fn dirfd(raw: u64) -> u64 {
    raw as u32 as i32 as i64 as u64
}

/* Opened O_WRONLY or O_RDWR: what a write through the descriptor needs. */
pub fn writes(flags: u64) -> bool {
    flags & (O_WRONLY | O_RDWR) != 0
}

pub fn wants_read(flags: u64) -> bool {
    flags & O_WRONLY == 0
}
