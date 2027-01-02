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

//! A host double of the capsule `Guest` (guest/handle.rs), holding only
//! the fields the mounted call files read: one span of memory, the working
//! directory, the descriptor table, the link table of the family (the real one,
//! guest/links.rs), the futex waiters with their deadlines and bitsets, and
//! the calls parked on descriptors. Its reads fail outside the span, as a
//! peer read of an address the guest does not hold fails, and so do its
//! writes. Waking, requeueing and forgetting a futex waiter are
//! guest/threads/futex.rs, mounted beside it (threads.rs), each wake
//! answered through the mk_foreign_reply of the libc shim.

use alloc::vec::Vec;

use super::links::Links;
use super::memory::Memory;
use super::{Blocked, Kind};

/// A descriptor as the *at calls and /proc read it: what it is, the path
/// it was opened at, its offset, the handle behind a pipe or a socket, and
/// how it was opened.
pub struct Fd {
    pub kind: Kind,
    pub path: Vec<u8>,
    pub offset: u64,
    pub handle: u32,
    pub writable: bool,
    pub nonblock: bool,
    pub cloexec: bool,
}

impl Fd {
    pub fn new(kind: Kind, path: Vec<u8>) -> Fd {
        Fd { kind, path, offset: 0, handle: 0, writable: false, nonblock: false, cloexec: false }
    }

    pub fn is_open(&self) -> bool {
        self.kind != Kind::Free
    }
}

#[derive(Default)]
pub struct Guest {
    /// The one span of memory the guest holds, at `base`.
    pub base: u64,
    pub mem: Vec<u8>,
    pub cwd: Vec<u8>,
    pub fds: Vec<Fd>,
    pub links: Links,
    /// (thread, word) for each thread parked on a futex, oldest first.
    pub waits: Vec<(u32, u64)>,
    /// (thread, bitset) for each wait that named one.
    pub futex_bits: Vec<(u32, u32)>,
    /// (monotonic deadline in ms, thread) for each wait that has one.
    pub futex_until: Vec<(u64, u32)>,
    /// Calls waiting on descriptors, which the end of a thread drops.
    pub blocked: Vec<Blocked>,
    pub pid: u32,
    /// The spans the guest holds, for where the next mapping goes.
    pub regions: Vec<super::Region>,
    /// The mapping cursor.
    pub mmap_next: u64,
}

impl Guest {
    pub fn read(&self, addr: u64, len: usize) -> Option<Vec<u8>> {
        let from = usize::try_from(addr.checked_sub(self.base)?).ok()?;
        let to = from.checked_add(len)?;
        self.mem.get(from..to).map(<[u8]>::to_vec)
    }

    /// `len` bytes from `bytes` at `addr`, all of them or none, as a peer
    /// write is; the count written, or EFAULT.
    pub fn write(&mut self, addr: u64, bytes: &[u8]) -> i64 {
        let at = addr.checked_sub(self.base).and_then(|a| usize::try_from(a).ok());
        let span = at.and_then(|a| self.mem.get_mut(a..a.checked_add(bytes.len())?));
        match span {
            Some(span) => {
                span.copy_from_slice(bytes);
                bytes.len() as i64
            }
            None => -crate::linux::abi::errno::EFAULT,
        }
    }

    /// Where a mapping goes is decided before anything is unmapped.
    pub fn unmap(&mut self, _at: u64, _len: u64) -> i64 {
        0
    }

    /// guest/sigwake.rs `rearm` marks a woken thread for a tick stop when
    /// a signal is still waiting for it. No signal is ever queued here, so
    /// there is never one to mark.
    pub fn rearm(&self, _tid: u32) {}
}

impl Memory for Guest {
    fn read_at(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        self.read(at, len)
    }

    fn write_at(&self, _at: u64, _bytes: &[u8]) -> i64 {
        -(crate::linux::abi::errno::EFAULT)
    }
}
