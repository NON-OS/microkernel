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

//! The label of a thread (MkThreadName): the name a program gives one of its own
//! threads, for a process list to show. Never a process name.

use crate::syscall::{call_raw, N_MK_THREAD_NAME};

/// The most bytes the kernel keeps of a label.
pub const THREAD_LABEL_LEN: usize = 16;

/// Label the calling thread `name`, cut by the kernel at the last whole
/// character in 16 bytes. 0, or EINVAL for a name that is not text or holds
/// a control character, EFAULT for one not in the memory of this process.
pub fn mk_thread_name_set(name: &[u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_THREAD_NAME, [0, 0, name.as_ptr() as u64, name.len() as u64, 0, 0]) }
}

/// `pid` label into `out`: its length, or ESRCH for a thread there is not
/// or this process may not read (those of another process, unless this one hosts
/// it or holds AttestRead or ProcessControl), EINVAL for an `out` too short.
pub fn mk_thread_name_get(pid: u32, out: &mut [u8; THREAD_LABEL_LEN]) -> i64 {
    let args = [1, u64::from(pid), out.as_mut_ptr() as u64, out.len() as u64, 0, 0];
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_THREAD_NAME, args) }
}
