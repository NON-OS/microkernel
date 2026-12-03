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

//! The one raw call the vfs makes: MkThreadGroup, which names the process a
//! sender's handles belong to.

const THREAD_GROUP: i64 = u32::from_le_bytes(*b"MTGR") as i64;
const ENOSYS: i64 = -38;
const ENOENT: i64 = -2;

/// MkThreadGroup as the kernel answers it for a single-threaded process:
/// every pid here is its own process. Any other raw call is ENOSYS.
pub fn mk_syscall_raw(nr: i64, args: [u64; 6]) -> i64 {
    if nr != THREAD_GROUP {
        return ENOSYS;
    }
    match u32::try_from(args[0]) {
        Ok(pid) => i64::from(pid),
        Err(_) => ENOENT,
    }
}
