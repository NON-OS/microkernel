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

//! The toolchain bundles of the tools partition (adr/0024): only the vfs
//! the kernel spawned and marked, and the two disk installers, may make
//! either call; any other caller is EPERM.

use crate::syscall::{call_raw, N_MK_TOOLCHAIN_LIST, N_MK_TOOLCHAIN_READ};

/// The bytes of one MkToolchainList answer: name field, root, body length.
pub const TOOLCHAIN_ENTRY_LEN: usize = 72;

/// MkToolchainList: the name field, root and body length of the bundle at
/// `index` into `out`. 0; ENOENT past the last bundle, EIO while no list
/// is read.
pub fn mk_toolchain_list(index: u64, out: &mut [u8; TOOLCHAIN_ENTRY_LEN]) -> i64 {
    // SAFETY: the pointer is of the borrowed array, live and as long as the
    // answer the kernel writes for the call.
    unsafe { call_raw(N_MK_TOOLCHAIN_LIST, [index, out.as_mut_ptr() as u64, 0, 0, 0, 0]) }
}

/// MkToolchainRead: `buf.len()` bytes, at most 1 MiB, of the body of bundle
/// `index` from `offset`, each checked against its chunk hash. Its length;
/// EBADMSG for a bundle refused for the boot, EIO for a failed disk read,
/// EAGAIN while another thread reads its hashes, EINVAL off the body.
pub fn mk_toolchain_read(index: u64, offset: u64, buf: &mut [u8]) -> i64 {
    let (p, n) = (buf.as_mut_ptr() as u64, buf.len() as u64);
    // SAFETY: the pointer is of the borrowed slice, live and `n` bytes long
    // for the call.
    unsafe { call_raw(N_MK_TOOLCHAIN_READ, [index, offset, n, p, 0, 0]) }
}
