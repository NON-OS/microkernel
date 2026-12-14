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
//! Sleeping and waking. A thread counts itself asleep before it parks,
//! and a wake is asked of the host only while one is: a decoding step
//! posts its rounds back to back, and on NONOS each wake is a system call
//! under the futex lock of the kernel, paid every round even with every
//! worker awake and polling.

use super::crew_state::{settle, Crew, Park};
use super::crew_tally::Tally;
use core::sync::atomic::{fence, AtomicU32, Ordering};

impl<P: Park> Crew<P> {
    /// Parks on `word` while it holds `seen`, counted asleep meanwhile.
    pub(super) fn nap(&self, word: &AtomicU32, seen: u32) {
        self.asleep.fetch_add(1, Ordering::SeqCst);
        Tally::add(&self.tally.naps, 1);
        // Paired with the fence of `rouse`: either the waker sees this
        // sleeper, or the host reads the word after it moved and returns.
        fence(Ordering::SeqCst);
        self.park.wait(word, seen);
        self.asleep.fetch_sub(1, Ordering::SeqCst);
    }

    /// Wakes the sleepers of `word`, once it has moved, if any thread is
    /// asleep.
    pub(super) fn rouse(&self, word: &AtomicU32) {
        fence(Ordering::SeqCst);
        if self.asleep.load(Ordering::SeqCst) != 0 {
            Tally::add(&self.tally.wakes, 1);
            self.park.wake_all(word);
        }
    }

    /// Returns once `word` holds a value `ready` accepts, parking between
    /// polls.
    pub(super) fn wait_for(&self, word: &AtomicU32, ready: impl Fn(u32) -> bool) {
        loop {
            let v = settle(word, &ready);
            if ready(v) {
                return;
            }
            self.nap(word, v);
        }
    }
}
