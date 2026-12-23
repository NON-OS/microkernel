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

pub const EPERM: i32 = -1;
pub const ENOENT: i32 = -2;
pub const EIO: i32 = -5;
pub const EBADF: i32 = -9;
/// A lock another handle holds: ask again (EWOULDBLOCK).
pub const EAGAIN: i32 = -11;
pub const EACCES: i32 = -13;
pub const EBUSY: i32 = -16;
pub const EEXIST: i32 = -17;
pub const ENODEV: i32 = -19;
pub const ENOTDIR: i32 = -20;
pub const EISDIR: i32 = -21;
pub const EINVAL: i32 = -22;
/// Every handle of `/toolchains` open, across all processes.
pub const ENFILE: i32 = -23;
/// A process holding all the handles of `/toolchains` it may.
pub const EMFILE: i32 = -24;
pub const ENOSPC: i32 = -28;
/// A write under a tree served read only, `/toolchains`.
pub const EROFS: i32 = -30;
/// A name longer than a bundle of `/toolchains` can hold.
pub const ENAMETOOLONG: i32 = -36;
pub const ENOTEMPTY: i32 = -39;
pub const ELOOP: i32 = -40;
pub const EMSGSIZE: i32 = -90;
/// The store on the disk does not decode: Linux "structure needs
/// cleaning", which its filesystems answer for on-disk corruption.
pub const EUCLEAN: i32 = -117;
