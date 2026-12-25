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
//! The words a capability call is given, narrowed to what the core takes:
//! a handle to 32 bits, rights to 16, a kind to 8, a message length to
//! `MSG_BYTES`, and the landing slot a receive `info` names. Pure, so the
//! host tests drive these narrowings on any word a program can pass; the
//! copying from user memory is `message`, not this file.

use super::errno_of::ERRNO_BADF;
use crate::capabilities::core::msg_wire::MSG_BYTES;
use crate::syscall::microkernel::errnos::ERRNO_INVAL;

/// A handle: one past 32 bits names no slot (EBADF).
pub(super) fn handle(x: u64) -> Result<u32, i64> {
    u32::try_from(x).map_err(|_| ERRNO_BADF)
}

/// Rights: past 16 bits, EINVAL.
pub(super) fn rights(x: u64) -> Result<u16, i64> {
    u16::try_from(x).map_err(|_| ERRNO_INVAL)
}

/// An object kind: past 8 bits, EINVAL. A kind that fits but that the core
/// does not make is refused by the core (`MakeError::NotMade`).
pub(super) fn kind(x: u64) -> Result<u8, i64> {
    u8::try_from(x).map_err(|_| ERRNO_INVAL)
}

/// The length of a message a caller sends: past `MSG_BYTES`, EINVAL.
pub(super) fn msg_len(len: u64) -> Result<usize, i64> {
    usize::try_from(len).ok().filter(|&n| n <= MSG_BYTES).ok_or(ERRNO_INVAL)
}

/// The landing slot, the second word of a receive `info`, as a handle.
pub(super) fn landing(word: [u8; 8]) -> Result<u32, i64> {
    handle(u64::from_le_bytes(word))
}

/// How many of a message's `len` bytes a buffer of `cap` bytes takes.
pub(super) fn fits(len: usize, cap: u64) -> usize {
    len.min(usize::try_from(cap).unwrap_or(usize::MAX))
}
