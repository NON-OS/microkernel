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
//! Who a pid is, as the kernel names it.

use nonos_libc::PROC_NAME_LEN;

use super::read::table;

/// The spawn name and capability mask of `pid`, or `None` when the kernel does
/// not answer or the pid is not running. This capsule holds AttestRead, so the
/// kernel shows it every process mask rather than the redacted zero. The
/// whole table is searched, not the first MAX_PROCS entries of it.
pub fn identity(pid: u32) -> Option<([u8; PROC_NAME_LEN], usize, u64)> {
    if pid == 0 {
        return None;
    }
    let e = table()?.into_iter().find(|e| e.pid == pid)?;
    Some((e.name, (e.name_len as usize).min(PROC_NAME_LEN), e.caps))
}
