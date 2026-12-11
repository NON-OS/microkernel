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

use crate::syscall::{call_raw, N_MK_FILE_ROOT};

/// The one tree `pid` may reach in the store, written to `buf`.
///
/// Ok(None): the whole store is open to it. Ok(Some(n)): it is held below
/// the absolute path in `buf[..n]`. Err(errno): ESRCH when no live process
/// has `pid`, which the file service treats as a refusal, never as the whole
/// store; EPERM unless the caller is `pid` process or the file service;
/// ERANGE when the root does not fit in `buf`.
pub fn mk_file_root(pid: u32, buf: &mut [u8]) -> Result<Option<usize>, i64> {
    let rc =
        // SAFETY: any pointer passed is from the borrowed slices of this function or
        // references, live and as long as the length beside it for the call.
        unsafe { call_raw(N_MK_FILE_ROOT, [pid as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0]) };
    match rc {
        0 => Ok(None),
        n if n > 0 => Ok(Some(n as usize)),
        e => Err(e),
    }
}
