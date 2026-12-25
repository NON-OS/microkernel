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
//! Messages between user memory and the core: up to 64 bytes, carried as
//! the eight little-endian words of `core::ipc::Msg`, and the caller and
//! deadline every endpoint call takes.

use super::errno_of::ERRNO_BADF;
use crate::capabilities::calls::Caller;
use crate::capabilities::core::deadline::{deadline as core_deadline, Deadline};
use crate::capabilities::core::ipc::Msg;
use crate::capabilities::core::msg_wire::{decode, encode, MSG_BYTES};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_SRCH};
use crate::usercopy::{copy_from_user, copy_to_user, validate_user_write};

/// The calling thread, its process table pid and the key of the process.
pub(super) fn who() -> Result<Caller, i64> {
    let tid = crate::process::current_pid().ok_or(ERRNO_SRCH)?;
    let (group, key) = super::objects::caller().ok_or(ERRNO_SRCH)?;
    Ok(Caller { group, key, tid })
}

/// The `len` bytes at `ptr` as a message.
pub(super) fn take(ptr: u64, len: u64) -> Result<Msg, i64> {
    let n = usize::try_from(len).ok().filter(|&n| n <= MSG_BYTES).ok_or(ERRNO_INVAL)?;
    let mut bytes = [0u8; MSG_BYTES];
    if n > 0 {
        copy_from_user(ptr, &mut bytes[..n]).map_err(|_| ERRNO_FAULT)?;
    }
    decode(&bytes[..n]).ok_or(ERRNO_INVAL)
}

/// Checked before a call that may block, so what it receives is not lost
/// to a buffer that cannot take it. A zero length or pointer asks for
/// nothing there.
pub(super) fn writable(ptr: u64, len: u64) -> Result<(), i64> {
    if ptr == 0 || len == 0 {
        return Ok(());
    }
    let n = usize::try_from(len).map_err(|_| ERRNO_INVAL)?.min(MSG_BYTES);
    validate_user_write(ptr, n).map_err(|_| ERRNO_FAULT)
}

/// `msg` into the `cap` bytes at `ptr`, as much as fits; its full length.
pub(super) fn give(msg: &Msg, ptr: u64, cap: u64) -> Result<i64, i64> {
    let (bytes, len) = encode(msg);
    let n = len.min(usize::try_from(cap).unwrap_or(usize::MAX));
    if ptr != 0 && n > 0 {
        copy_to_user(ptr, &bytes[..n]).map_err(|_| ERRNO_FAULT)?;
    }
    Ok(len as i64)
}

/// A word, eight bytes little-endian, at `out` unless it is 0.
pub(super) fn word(v: u64, out: u64) -> Result<(), i64> {
    if out == 0 {
        return Ok(());
    }
    copy_to_user(out, &v.to_le_bytes()).map_err(|_| ERRNO_FAULT)
}

/// The landing slot a receive 16-byte `info` names at offset 8, checked
/// writable for the answer; 0 for no `info`.
pub(super) fn info_in(info: u64) -> Result<u32, i64> {
    if info == 0 {
        return Ok(0);
    }
    validate_user_write(info, 16).map_err(|_| ERRNO_FAULT)?;
    let mut b = [0u8; 8];
    copy_from_user(info.saturating_add(8), &mut b).map_err(|_| ERRNO_FAULT)?;
    u32::try_from(u64::from_le_bytes(b)).map_err(|_| ERRNO_BADF)
}

/// The badge at `info` and the slot a capability landed in after it.
pub(super) fn info_out(info: u64, badge: u64, landed: u32) -> Result<(), i64> {
    word(badge, info)?;
    if info != 0 {
        word(u64::from(landed), info.saturating_add(8))?;
    }
    Ok(())
}

/// A timeout in nanoseconds as a deadline in milliseconds of the kernel
/// clock (core::deadline); the flag is true for a poll.
pub(super) fn deadline(timeout_ns: u64) -> (Option<u64>, bool) {
    match core_deadline(crate::time::timestamp_millis(), timeout_ns) {
        Deadline::Poll(now) => (Some(now), true),
        Deadline::At(at) => (Some(at), false),
        Deadline::Never => (None, false),
    }
}
