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

//! What Linux answers a struct open_how with before any name is read,
//! written out from its openat2 and build_open_flags and its own numbers
//! (<asm-generic/errno-base.h>, <linux/openat2.h>, x86_64 fcntl.h), so
//! the shipped checks are held to the kernel and not to themselves. For
//! the regression tests and the openat2 fuzz target.

pub const E2BIG: i64 = 7;
pub const EAGAIN: i64 = 11;
pub const EINVAL: i64 = 22;

pub const NO_XDEV: u64 = 0x01;
pub const NO_SYMLINKS: u64 = 0x04;
pub const BENEATH: u64 = 0x08;
pub const IN_ROOT: u64 = 0x10;
pub const CACHED: u64 = 0x20;

/// VALID_OPEN_FLAGS on x86_64.
pub const VALID: u64 = 0o37777703;
/// O_CREAT and __O_TMPFILE: the flags that make a file, and so take a mode.
const CREATES: u64 = 0o100 | 0o20000000;

/// The errno for a struct open_how of `size` bytes, `raw` its first bytes
/// (at least 24), or None when Linux goes on to the name. CACHED is
/// answered EAGAIN, which Linux may answer it with at any lookup.
pub fn linux_how(size: u64, raw: &[u8], flags: u64, mode: u64, rules: u64) -> Option<i64> {
    match () {
        _ if size < 24 => Some(EINVAL),
        _ if size > 4096 || raw[24..].iter().any(|b| *b != 0) => Some(E2BIG),
        _ if flags & !VALID != 0 || rules & !0x3f != 0 => Some(EINVAL),
        _ if rules & BENEATH != 0 && rules & IN_ROOT != 0 => Some(EINVAL),
        _ if flags & CREATES == 0 && mode != 0 || mode & !0o7777 != 0 => Some(EINVAL),
        _ if rules & CACHED != 0 => Some(EAGAIN),
        _ => None,
    }
}
