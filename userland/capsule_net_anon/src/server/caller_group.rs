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

//! The process a caller belongs to, which its streams are isolated by
//! (circuit/isolation.rs). The kernel reports the sending thread; an app's
//! threads are one app, and keyed apart they would each take circuits of
//! their own out of the eight.

use nonos_libc::mk_syscall_raw;

const THREAD_GROUP: i64 = u32::from_le_bytes(*b"MTGR") as i64;

/// The thread group of `pid`, its process. `pid` itself when the kernel
/// names none: a pid is in one process only, so that divides an app's
/// streams further, and never joins two apps' streams.
pub fn group(pid: u32) -> u32 {
    let g = mk_syscall_raw(THREAD_GROUP, [u64::from(pid), 0, 0, 0, 0, 0]);
    u32::try_from(g).ok().filter(|g| *g != 0).unwrap_or(pid)
}
