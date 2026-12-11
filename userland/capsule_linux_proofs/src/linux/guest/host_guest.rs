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
//! directory, the descriptor table, the family link
//! table (the real one, guest/links.rs) and the futex waiters. Its reads
//! fail outside the span, as a peer read of an address the guest does not
//! hold fails, and it takes no writes: the mounted readers write nothing.
//! Its `wake` is guest/threads/futex.rs `wake`, the reply each waiter is
//! woken by left out: the waiters are picked by the real futex_pick, and
//! every one picked counts as woken, since no thread here can be gone.

use alloc::vec::Vec;

use super::futex_pick::{pick, MATCH_ANY};
use super::links::Links;
use super::memory::Memory;
use super::Kind;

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
}

impl Guest {
    pub fn read(&self, addr: u64, len: usize) -> Option<Vec<u8>> {
        let from = usize::try_from(addr.checked_sub(self.base)?).ok()?;
        let to = from.checked_add(len)?;
        self.mem.get(from..to).map(<[u8]>::to_vec)
    }

    pub fn wake(&mut self, uaddr: u64, count: u64) -> u64 {
        let bits = |t: u32| self.futex_bits.iter().find(|w| w.0 == t).map_or(MATCH_ANY, |w| w.1);
        let picked = pick(&self.waits, bits, uaddr, MATCH_ANY, count);
        let taken: Vec<u32> = picked.iter().map(|at| self.waits[*at].0).collect();
        for tid in &taken {
            self.waits.retain(|w| w.0 != *tid);
            self.futex_bits.retain(|w| w.0 != *tid);
        }
        taken.len() as u64
    }
}

impl Memory for Guest {
    fn read_at(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        self.read(at, len)
    }

    fn write_at(&self, _at: u64, _bytes: &[u8]) -> i64 {
        -(crate::linux::abi::errno::EFAULT)
    }
}
