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


/// MkThreadGroup: a thread's process, or a process's own pid.
const THREAD_GROUP: i64 = u32::from_le_bytes(*b"MTGR") as i64;

/// The process `pid` runs in, as the kernel holds it; None for a pid the
/// kernel no longer names, which is then nobody's and is refused.
pub fn group_of(pid: u32) -> Option<u32> {
    if pid == 0 {
        return None;
    }
    let g = nonos_libc::mk_syscall_raw(THREAD_GROUP, [u64::from(pid), 0, 0, 0, 0, 0]);
    match u32::try_from(g) {
        Ok(g) if g != 0 => Some(g),
        _ => None,
    }
}
