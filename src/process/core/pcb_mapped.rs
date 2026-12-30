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

//! What a process has mapped by mmap and not unmapped, and how many unmaps it
//! has made, kept on its own block (syscall/microkernel/memory/accounting):
//! every process has one, however many run, so the first unmaps of each are
//! said and the rest counted, as munmap_rule.rs means. A thread's mappings
//! are its program's, so they are kept on the block of its group's leader.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub struct Mapped {
    bytes: AtomicU64,
    unmaps: AtomicU32,
}

impl Mapped {
    pub const fn new() -> Self {
        Self { bytes: AtomicU64::new(0), unmaps: AtomicU32::new(0) }
    }

    /// The bytes it holds mapped now.
    pub fn bytes(&self) -> u64 {
        self.bytes.load(Ordering::Relaxed)
    }

    /// `size` more bytes mapped: the total now.
    pub fn mapped(&self, size: u64) -> u64 {
        let old = self.bytes.fetch_add(size, Ordering::Relaxed);
        old.saturating_add(size)
    }

    /// `size` bytes unmapped: the total now, and how many unmaps came before.
    pub fn unmapped(&self, size: u64) -> (u64, u32) {
        let old = self
            .bytes
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.saturating_sub(size)))
            .unwrap_or_else(|v| v);
        let before = self
            .unmaps
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| Some(n.saturating_add(1)))
            .unwrap_or_else(|n| n);
        (old.saturating_sub(size), before)
    }

    /// The bytes it still holds and its unmaps so far, both from zero again:
    /// the program ended, and what it held goes back to the system total.
    pub fn take(&self) -> (u64, u32) {
        (self.bytes.swap(0, Ordering::Relaxed), self.unmaps.swap(0, Ordering::Relaxed))
    }
}

impl Default for Mapped {
    fn default() -> Self {
        Self::new()
    }
}
