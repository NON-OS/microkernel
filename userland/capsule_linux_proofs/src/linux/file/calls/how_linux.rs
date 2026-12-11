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
pub const O_CREAT: u64 = 0o100;
pub const O_TRUNC: u64 = 0o1000;
pub const O_DIRECTORY: u64 = 0o200000;
pub const O_PATH: u64 = 0o10000000;
/// __O_TMPFILE; O_TMPFILE is it with O_DIRECTORY.
pub const TMPFILE: u64 = 0o20000000;
/// O_PATH_FLAGS: O_DIRECTORY, O_NOFOLLOW, O_PATH, O_CLOEXEC.
pub const PATH_FLAGS: u64 = 0o200000 | 0o400000 | O_PATH | 0o2000000;

/// The errno for a struct open_how of `size` bytes, `raw` its first bytes
/// (at least 24), or None when Linux goes on to the name. CACHED is
/// answered EAGAIN, which Linux answers it with for O_CREAT, O_TRUNC and
/// __O_TMPFILE and may answer it with at any other lookup; only after
/// every EINVAL.
pub fn linux_how(size: u64, raw: &[u8], flags: u64, mode: u64, rules: u64) -> Option<i64> {
    match () {
        _ if size < 24 => Some(EINVAL),
        _ if size > 4096 || raw[24..].iter().any(|b| *b != 0) => Some(E2BIG),
        _ if flags & !VALID != 0 || rules & !0x3f != 0 => Some(EINVAL),
        _ if rules & BENEATH != 0 && rules & IN_ROOT != 0 => Some(EINVAL),
        _ if flags & CREATES == 0 && mode != 0 || mode & !0o7777 != 0 => Some(EINVAL),
        _ => linux_flags(flags & !0o2000000).or((rules & CACHED != 0).then_some(EAGAIN)),
    }
}

/// build_open_flags refusals of the flags themselves, O_CLOEXEC already
/// stripped: O_CREAT with O_DIRECTORY; __O_TMPFILE without O_DIRECTORY or
/// without MAY_WRITE in ACC_MODE ("\004\002\006\006"[flags & 3]); O_PATH
/// with a flag outside O_PATH_FLAGS.
pub fn linux_flags(flags: u64) -> Option<i64> {
    let may_write = b"\x04\x02\x06\x06"[(flags & 3) as usize] & 2 != 0;
    match () {
        _ if flags & (O_CREAT | O_DIRECTORY) == O_CREAT | O_DIRECTORY => Some(EINVAL),
        _ if flags & TMPFILE != 0 && (flags & O_DIRECTORY == 0 || !may_write) => Some(EINVAL),
        _ if flags & O_PATH != 0 && flags & !PATH_FLAGS != 0 => Some(EINVAL),
        _ => None,
    }
}

/// open and the flags of the openat as Linux takes them: build_open_how (an int,
/// VALID_OPEN_FLAGS kept, an O_PATH open cut to O_PATH_FLAGS), then
/// build_open_flags refusals, all before the name is read.
pub fn linux_open(flags: u64) -> Result<u64, i64> {
    let flags = flags as u32 as u64 & VALID;
    let flags = if flags & O_PATH != 0 { flags & PATH_FLAGS } else { flags };
    linux_flags(flags & !0o2000000).map_or(Ok(flags), Err)
}
