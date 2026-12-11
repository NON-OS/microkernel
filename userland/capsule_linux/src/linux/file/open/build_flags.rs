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

/*
 * The open flags as Linux fs/open.c takes them before any name is read:
 * the refusals build_open_flags makes of every open, openat2 included.
 * Pure and with the numbers of Linux (x86_64 fcntl.h), so the host
 * proofs mount it as it ships.
 */

const O_ACCMODE: u64 = 0o3;
const O_CREAT: u64 = 0o100;
const O_DIRECTORY: u64 = 0o200000;
const O_NOFOLLOW: u64 = 0o400000;
const O_CLOEXEC: u64 = 0o2000000;
const O_PATH: u64 = 0o10000000;
/* __O_TMPFILE: O_TMPFILE is this bit and O_DIRECTORY together. */
const TMPFILE: u64 = 0o20000000;
/* O_PATH_FLAGS: all an O_PATH open may carry. */
const PATH_FLAGS: u64 = O_DIRECTORY | O_NOFOLLOW | O_PATH | O_CLOEXEC;

const EINVAL: i64 = 22;

/*
 * build_open_flags EINVALs: O_CREAT beside O_DIRECTORY, which once made
 * a regular file; O_TMPFILE without O_DIRECTORY, or without write access
 * (ACC_MODE gives MAY_WRITE to O_WRONLY, O_RDWR and the access mode 3);
 * O_PATH beside anything but O_PATH_FLAGS, which only openat2 can reach,
 * the flags of the open being cut first.
 */
pub fn refused(flags: u64) -> Option<i64> {
    let flags = flags & !O_CLOEXEC;
    let creates_dir = flags & (O_CREAT | O_DIRECTORY) == O_CREAT | O_DIRECTORY;
    let tmpfile = flags & TMPFILE != 0;
    let tmp_bad = tmpfile && (flags & O_DIRECTORY == 0 || flags & O_ACCMODE == 0);
    let path_bad = flags & O_PATH != 0 && flags & !PATH_FLAGS != 0;
    (creates_dir || tmp_bad || path_bad).then_some(EINVAL)
}
