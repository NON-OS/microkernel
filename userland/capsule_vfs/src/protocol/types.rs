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

pub const MAGIC: u32 = 0x4E4F_5646; // "NOVF"
pub const VERSION: u16 = 1;

pub const OP_OPEN: u16 = 1;
pub const OP_CLOSE: u16 = 2;
pub const OP_READ: u16 = 3;
pub const OP_WRITE: u16 = 4;
pub const OP_STAT: u16 = 5;
pub const OP_LIST: u16 = 6;
pub const OP_HEALTHCHECK: u16 = 7;
pub const OP_MKDIR: u16 = 8;
pub const OP_UNLINK: u16 = 9;
pub const OP_RENAME: u16 = 10;
pub const OP_RMDIR: u16 = 11;
pub const OP_COPY: u16 = 12;
pub const OP_TRUNCATE: u16 = 13;
pub const OP_USAGE: u16 = 14;
pub const OP_CHMOD: u16 = 15;
pub const OP_SEEK: u16 = 16;
pub const OP_STORE_PERSIST: u16 = 17;
pub const OP_STORE_REMOVE: u16 = 18;
pub const OP_STORE_STATUS: u16 = 19;
pub const OP_STORE_INSTALL: u16 = 20;
pub const OP_STORE_UNINSTALL: u16 = 21;
pub const OP_DIRSTAT: u16 = 22;
pub const OP_JOURNAL_TOUCH: u16 = 23;
pub const OP_JOURNAL_LIST: u16 = 24;
pub const OP_SEARCH: u16 = 25;
/// A counter that moves whenever the store may have changed. Lets a caller poll
/// for change without asking for a directory listing it will throw away.
pub const OP_GENERATION: u16 = 26;
/// Set a file access and modification times, by path.
pub const OP_SETTIMES: u16 = 27;
/// In an OP_SETTIMES payload: leave this time as it is (utimensat UTIME_OMIT).
pub const TIME_OMIT: u64 = u64::MAX;
/// Set the advisory lock of an open handle: LOCK_UN, LOCK_SH or LOCK_EX.
pub const OP_LOCK: u16 = 28;
pub const LOCK_UN: u8 = 0;
pub const LOCK_SH: u8 = 1;
pub const LOCK_EX: u8 = 2;
/// Read at a named offset and leave the handle where it was: pread(2).
pub const OP_PREAD: u16 = 29;
/// Write at a named offset and leave the handle where it was: pwrite(2).
pub const OP_PWRITE: u16 = 30;
/// Make a link: u32 pid, u8 len, the link path, u8 len, the target text.
pub const OP_SYMLINK: u16 = 31;
/// Read a link: u32 pid, u8 len, the path; the reply is the target.
pub const OP_READLINK: u16 = 32;
/// Close the handle the caller's last open made, if it was never moved:
/// u32 pid. A client whose open got no answer in time sends it, as the
/// handle that open made never reached it.
pub const OP_CLOSE_LAST: u16 = 33;
/// Which children of a folder the disk keeps: u32 pid, u8 len, the folder.
/// The reply is, per child kept, u8 how (1 as in memory, 2 with other
/// bytes), u8 len and its name below the folder.
pub const OP_STORE_KEPT: u16 = 34;
/// Take the kept copy of a file off the disk: u32 pid, u8 len, the path.
/// Only the program that created the file in memory may.
pub const OP_STORE_FORGET: u16 = 35;
/// A header flag: act on a link at the last component, not through it.
pub const REQ_NOFOLLOW: u16 = 1 << 0;

// Set on the last OP_STORE_INSTALL chunk of an artifact: the RAM copy is
// complete and the whole file is handed to the on-device store.
pub const STORE_INSTALL_FINAL: u8 = 1 << 0;

// Seek whence values, matching the POSIX ordering std uses.
pub const SEEK_SET: u8 = 0;
pub const SEEK_CUR: u8 = 1;
pub const SEEK_END: u8 = 2;

pub const O_CREATE: u32 = 1 << 0;
pub const O_TRUNC: u32 = 1 << 1;
pub const O_APPEND: u32 = 1 << 2;
/// With O_CREATE: create the file, and refuse with EEXIST if the name is
/// taken, in the one request, so two clients creating the same name never
/// both succeed. Without O_CREATE it is EINVAL.
pub const O_EXCL: u32 = 1 << 3;
/// The caller means to write: a file without its owner-write bit is refused
/// with EACCES at the open, as open(2) refuses O_WRONLY. Without it the
/// handle is writable only if the file is, and a write finds out.
pub const O_WRITE: u32 = 1 << 4;

/// In the optional flags byte of an OP_MKDIR payload: make every missing directory
/// above the path too (mkdir -p). Without it the parent must be there.
pub const MKDIR_PARENTS: u8 = 1 << 0;
/// In the optional flags byte of an `OP_LIST` payload: the children of the
/// directory alone, one entry each, from after an optional name.
pub const LIST_CHILDREN: u8 = 1 << 0;
/// With or without LIST_CHILDREN: each link the caller made ends in a NUL
/// after its name. Asked for, so a reader that knows no mark never meets one.
pub const LIST_LINKS: u8 = 1 << 1;

pub const MAX_PATH_BYTES: u32 = 256;

// Reply record names carry a u8 length prefix, so a name that normalize() has
// pushed to 256 bytes cannot be expressed on the wire and is skipped instead of
// being truncated to a zero length that would desynchronize the whole reply.
pub const MAX_WIRE_NAME: usize = 255;
pub const MAX_DATA_BYTES: u32 = 65536;
pub const MAX_LIST_BYTES: u32 = 65536;
pub const MAX_PAYLOAD_BYTES: u32 = 65536;

// Distinct from ramfs (4294967297), keyring (4294967298), entropy
// (4294967299), crypto (4294967300).
pub const KERNEL_REPLY_ENDPOINT: u64 = 0x1_0000_0005;

pub const HDR_LEN: usize = 20;

#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub op: u16,
    pub flags: u16,
    pub request_id: u32,
    pub payload: &'a [u8],
}

/// An OP_SEARCH flag: a page of the search (store/fdtable/search_page.rs).
/// The query is followed by a u8 length and the name to go on after (0 for
/// the first page), and the reply's hits by a u8 length and the name the
/// next page goes on after (0 once the search is done).
pub const SEARCH_PAGED: u32 = 1 << 3;
