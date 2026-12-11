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

//! x86_64 syscall numbers (syscall_64.tbl) for sendfile, flock, truncate, the xattr family,
//! fallocate, preadv2, close_range, openat2, getrusage, sysinfo, the set*id calls and priority.

/*
 * Syscall numbers for the file, lock, xattr, id and usage calls, transcribed
 * from the x86_64 table.
 */

/* Files, their data and their locks; from syscall_64.tbl. */
pub const SENDFILE: u64 = 40;
pub const FLOCK: u64 = 73;
pub const FDATASYNC: u64 = 75;
pub const TRUNCATE: u64 = 76;
pub const CREAT: u64 = 85;
pub const SYNC: u64 = 162;
pub const SETXATTR: u64 = 188;
pub const LSETXATTR: u64 = 189;
pub const FSETXATTR: u64 = 190;
pub const GETXATTR: u64 = 191;
pub const LGETXATTR: u64 = 192;
pub const FGETXATTR: u64 = 193;
pub const LISTXATTR: u64 = 194;
pub const LLISTXATTR: u64 = 195;
pub const FLISTXATTR: u64 = 196;
pub const REMOVEXATTR: u64 = 197;
pub const LREMOVEXATTR: u64 = 198;
pub const FREMOVEXATTR: u64 = 199;
pub const FADVISE64: u64 = 221;
pub const READAHEAD: u64 = 187;
pub const FALLOCATE: u64 = 285;
pub const PREADV: u64 = 295;
pub const PWRITEV: u64 = 296;
pub const SYNCFS: u64 = 306;
pub const SYNC_FILE_RANGE: u64 = 277;
pub const COPY_FILE_RANGE: u64 = 326;
pub const PREADV2: u64 = 327;
pub const PWRITEV2: u64 = 328;
pub const CLOSE_RANGE: u64 = 436;
pub const OPENAT2: u64 = 437;

/* What the system is and what the process used; from syscall_64.tbl. */
pub const GETRUSAGE: u64 = 98;
pub const SYSINFO: u64 = 99;
pub const TIMES: u64 = 100;
pub const SETREUID: u64 = 113;
pub const SETREGID: u64 = 114;
pub const GETGROUPS: u64 = 115;
pub const SETGROUPS: u64 = 116;
pub const SETRESUID: u64 = 117;
pub const SETRESGID: u64 = 119;
pub const SETFSUID: u64 = 122;
pub const SETFSGID: u64 = 123;
pub const PERSONALITY: u64 = 135;
pub const GETPRIORITY: u64 = 140;
pub const SETPRIORITY: u64 = 141;
