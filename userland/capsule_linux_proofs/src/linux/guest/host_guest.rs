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
//! directory, the descriptor table kinds and paths, the family link
//! table (the real one, guest/links.rs). Its reads fail outside the span,
//! as a peer read of an address the guest does not hold fails, and it
//! takes no writes: the mounted readers write nothing.

use alloc::vec::Vec;

use super::links::Links;
use super::memory::Memory;
use super::Kind;

/// A descriptor as the *at calls read it: what it is and the path it was
/// opened at.
pub struct Fd {
    pub kind: Kind,
    pub path: Vec<u8>,
}

impl Fd {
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
}

impl Guest {
    pub fn read(&self, addr: u64, len: usize) -> Option<Vec<u8>> {
        let from = usize::try_from(addr.checked_sub(self.base)?).ok()?;
        let to = from.checked_add(len)?;
        self.mem.get(from..to).map(<[u8]>::to_vec)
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
