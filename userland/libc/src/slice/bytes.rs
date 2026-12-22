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
//! The byte-buffer calls: the pointer of each buffer goes with its own length.

use super::super::syscall::{
    call_raw, N_ADMIN_POLICY_PUSH, N_MK_ARGS, N_MK_DEBUG, N_MK_PROC_INPUT, N_MK_PROC_OUTPUT,
    N_MK_PROC_STAT, N_MK_STDIN_READ, N_MK_STORE_READ, N_MK_STORE_WRITE, N_MK_THREAD_GROUP,
};
use super::start_header::header_end;

const EINVAL: i64 = -22;
/// `ProcStatHeader` and `ProcStatEntry`, as procstat.rs asserts.
pub const PROC_STAT_HEADER_LEN: usize = 184;
pub const PROC_STAT_ENTRY_LEN: usize = 136;

fn call(num: i64, args: [u64; 6]) -> i64 {
    // SAFETY: every caller here passes only pointers taken from slices or a
    // `&mut` it borrows for the call, each with room for what the kernel
    // writes there; a Plain value takes any bytes.
    unsafe { call_raw(num, args) }
}

/// The process table into `buf`: the header, then as many entries as fit.
/// A `buf` with room for no entry asks only for the count.
pub fn proc_stat_into(buf: &mut [u8]) -> i64 {
    let room = buf.len().saturating_sub(PROC_STAT_HEADER_LEN) / PROC_STAT_ENTRY_LEN;
    let room = room.min(u32::MAX as usize) as u64;
    let ptr = if room == 0 { 0 } else { buf.as_mut_ptr() as u64 };
    call(N_MK_PROC_STAT, [ptr, room, 0, 0, 0, 0])
}

/// The header and the first entry into `out`, a `repr(C)` value that holds
/// them at its start (refused with EINVAL when it is shorter than both).
pub fn proc_stat_one<T: super::out::Plain>(out: &mut T) -> i64 {
    if core::mem::size_of::<T>() < PROC_STAT_HEADER_LEN + PROC_STAT_ENTRY_LEN {
        return EINVAL;
    }
    call(N_MK_PROC_STAT, [out as *mut T as u64, 1, 0, 0, 0, 0])
}

/// What `pid` has written to its output, into `buf`.
pub fn proc_output_into(pid: u32, buf: &mut [u8]) -> i64 {
    call(N_MK_PROC_OUTPUT, [pid as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0])
}

/// `bytes` to the input of `pid`.
pub fn proc_input(pid: u64, bytes: &[u8]) -> i64 {
    call(N_MK_PROC_INPUT, [pid, bytes.as_ptr() as u64, bytes.len() as u64, 0, 0, 0])
}

/// The input of this process, into `buf`.
pub fn stdin_read(buf: &mut [u8]) -> i64 {
    call(N_MK_STDIN_READ, [buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0, 0])
}

/// The arguments of this process, into `buf`, without a leading start header
/// (`start_header`): every exec and install from the Terminal carries one,
/// and the programs that read their words raw take them as arguments. An
/// empty `buf` passes address 0, as the length probe always has, so the
/// kernel only says the length; that length, and the one a `buf` too short
/// is told, count the header, so they bound what a read returns.
pub fn args_into(buf: &mut [u8]) -> i64 {
    let at = if buf.is_empty() { 0 } else { buf.as_mut_ptr() as u64 };
    let rc = call(N_MK_ARGS, [at, buf.len() as u64, 0, 0, 0, 0]);
    let Some(got) = usize::try_from(rc).ok().and_then(|n| buf.get_mut(..n)) else {
        return rc;
    };
    let skip = header_end(got);
    got.copy_within(skip.., 0);
    got.len().checked_sub(skip).and_then(|n| i64::try_from(n).ok()).unwrap_or(rc)
}

/// One diagnostic line on the boot serial; empty is refused.
pub fn debug_line(line: &[u8]) -> i64 {
    if line.is_empty() {
        return EINVAL;
    }
    call(N_MK_DEBUG, [line.as_ptr() as u64, line.len() as u64, 0, 0, 0, 0])
}

/// Read `buf.len()` bytes, whole sectors, from `lba`; empty is refused.
pub fn store_read(lba: u64, buf: &mut [u8]) -> i64 {
    if buf.is_empty() {
        return EINVAL;
    }
    call(N_MK_STORE_READ, [lba, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0])
}

/// Write `bytes`, whole sectors, at `lba`; empty is refused.
pub fn store_write(lba: u64, bytes: &[u8]) -> i64 {
    if bytes.is_empty() {
        return EINVAL;
    }
    call(N_MK_STORE_WRITE, [lba, bytes.as_ptr() as u64, bytes.len() as u64, 0, 0, 0])
}

/// Push one policy field; a value past `u32::MAX` bytes is refused.
pub fn admin_policy_push(field_id: u32, kind: u32, value: &[u8]) -> i64 {
    let Ok(len) = u32::try_from(value.len()) else { return EINVAL };
    call(
        N_ADMIN_POLICY_PUSH,
        [field_id as u64, kind as u64, value.as_ptr() as u64, len as u64, 0, 0],
    )
}

/// The thread group (the process) `pid` belongs to, or the errno.
pub fn mk_thread_group(pid: u32) -> i64 {
    call(N_MK_THREAD_GROUP, [pid as u64, 0, 0, 0, 0, 0])
}
