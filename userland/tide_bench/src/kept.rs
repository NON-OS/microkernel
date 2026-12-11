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
//! The bench programs' allocator: those of the system, except that a few freed
//! large blocks are kept and handed back to the next request of the same
//! size and alignment. A forward pass asks for the same large buffers
//! layer after layer; kept, each is mapped and faulted in once rather than
//! on every matmul.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};
use std::alloc::Layout;

/// Blocks at least this large are kept when freed.
pub(super) const LARGE: usize = 1 << 20;
/// Kept blocks at most.
const SLOTS: usize = 16;
/// Bytes kept at most; a freed block beyond this goes back to the system.
const KEPT_BYTES: usize = 1 << 30;

/// Kept blocks as (address, size, alignment); address 0 is an empty slot.
struct Shelf {
    blocks: [(usize, usize, usize); SLOTS],
    bytes: usize,
}

pub(crate) struct Kept {
    lock: AtomicBool,
    shelf: UnsafeCell<Shelf>,
}

// SAFETY: the shelf is only reached inside `with`, which holds `lock`, so
// no two threads touch it at once.
unsafe impl Sync for Kept {}

impl Kept {
    pub(crate) const fn new() -> Self {
        let shelf = Shelf { blocks: [(0, 0, 0); SLOTS], bytes: 0 };
        Kept { lock: AtomicBool::new(false), shelf: UnsafeCell::new(shelf) }
    }

    fn with<R>(&self, f: impl FnOnce(&mut Shelf) -> R) -> R {
        while self.lock.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            core::hint::spin_loop();
        }
        // SAFETY: `lock` is held from here until the store below, so this
        // is the only reference to the shelf; `f` does not allocate.
        let r = f(unsafe { &mut *self.shelf.get() });
        self.lock.store(false, Ordering::Release);
        r
    }

    /// A kept block of exactly `l` size and alignment, taken off the shelf.
    pub(super) fn take(&self, l: Layout) -> Option<*mut u8> {
        self.with(|s| {
            let i = s.blocks.iter().position(|&(a, n, al)| a != 0 && n == l.size() && al == l.align())?;
            let (a, n, _) = core::mem::take(&mut s.blocks[i]);
            s.bytes -= n;
            Some(a as *mut u8)
        })
    }

    /// Puts `p` on the shelf when a slot and the byte budget allow.
    pub(super) fn keep(&self, p: *mut u8, l: Layout) -> bool {
        self.with(|s| {
            let Some(i) = s.blocks.iter().position(|b| b.0 == 0) else { return false };
            if s.bytes + l.size() > KEPT_BYTES {
                return false;
            }
            s.blocks[i] = (p as usize, l.size(), l.align());
            s.bytes += l.size();
            true
        })
    }
}
