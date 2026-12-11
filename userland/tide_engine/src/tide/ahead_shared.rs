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
//! `ahead` shared queue of spans and their slots.

use super::SpanBuf;
use crate::pool::Park;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

pub(super) const WANTED: u32 = 0;
pub(super) const READ: u32 = 1;
pub(super) const FAILED: u32 = 2;
/// A slot never posted: the heap had no room for its span.
pub(super) const NO_MEMORY: u32 = 3;

/// One span to read: its range and the buffer it is read into.
pub(super) struct Slot {
    pub(super) state: AtomicU32,
    pub(super) start: u64,
    pub(super) buf: UnsafeCell<SpanBuf>,
}

// SAFETY: `buf` is touched by the reader only while `state` is WANTED and
// by the tide only once it reads READ or FAILED (Acquire, after the
// reader Release store), so the two never hold it at once.
unsafe impl Sync for Slot {}

/// A lock held for a push or a pop, never across a read.
pub(super) struct Queue {
    held: AtomicBool,
    spans: UnsafeCell<VecDeque<Arc<Slot>>>,
}

// SAFETY: `spans` is touched only while `held` is set by this thread.
unsafe impl Sync for Queue {}

impl Queue {
    pub(super) fn with<T>(&self, f: impl FnOnce(&mut VecDeque<Arc<Slot>>) -> T) -> T {
        while self.held.swap(true, Ordering::Acquire) {
            core::hint::spin_loop();
        }
        // SAFETY: this thread set `held`; no other touches `spans` now.
        let out = f(unsafe { &mut *self.spans.get() });
        self.held.store(false, Ordering::Release);
        out
    }
}

pub(super) struct Shared<P> {
    pub(super) queue: Queue,
    /// Counts spans posted and the stop, for the reader to sleep on.
    pub(super) posted: AtomicU32,
    pub(super) stop: AtomicBool,
    pub(super) read: AtomicU64,
    pub(super) park: P,
}

impl<P: Park> Shared<P> {
    pub(super) fn new(park: P) -> Shared<P> {
        let queue = Queue { held: AtomicBool::new(false), spans: UnsafeCell::default() };
        let (stop, read) = (AtomicBool::new(false), AtomicU64::new(0));
        Shared { queue, posted: AtomicU32::new(0), stop, read, park }
    }

    /// Queues `slot` for the reader and wakes it.
    pub(super) fn post(&self, slot: Arc<Slot>) {
        self.queue.with(|q| q.push_back(slot));
        self.posted.fetch_add(1, Ordering::Release);
        self.park.wake_all(&self.posted);
    }
}
