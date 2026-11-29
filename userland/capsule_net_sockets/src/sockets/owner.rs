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

//! Whose a socket is: the process of the thread that asks.
//!
//! A thread is a pid of its own, and sockets were keyed by it, so a socket
//! made on one thread of a program was no handle on another: a stream read
//! on one thread and written on another, an accept loop handing connections
//! to workers. Sockets, and the per-owner limit, belong to the process; they
//! are reaped when the process ends, not when the thread that made them
//! does. Replies still go to the thread that asked.

use nonos_libc::mk_syscall_raw;

/// MkThreadGroup: a thread's process, or a process's own pid.
const THREAD_GROUP: i64 = u32::from_le_bytes(*b"MTGR") as i64;

/// The process `sender` runs in. A pid the kernel no longer names (the
/// sender ended after asking) keeps its own pid: nothing it opens outlives
/// the next reap.
pub fn process_of(sender: u32) -> u32 {
    if sender == 0 {
        return 0;
    }
    match u32::try_from(mk_syscall_raw(THREAD_GROUP, [u64::from(sender), 0, 0, 0, 0, 0])) {
        Ok(g) if g != 0 => g,
        _ => sender,
    }
}
