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

//! `SeqLock::write`: takes the lock by moving the sequence from even to odd,
//! stores the words, and returns it to even so readers can validate.

use core::hint::spin_loop;
use core::sync::atomic::{fence, Ordering};

use super::pure::{bump, is_stable};
use super::state::SeqLock;

impl<const N: usize> SeqLock<N> {
    /// Publish a new value. The writer takes the lock by moving the sequence
    /// from even to odd, so writers exclude one another and no caller has to
    /// serialise them. The sequence stays odd for the duration of the write
    /// and goes back to even on completion, so a reader that observes the odd
    /// sequence or a change across its read retries.
    pub fn write(&self, value: [u64; N]) {
        let start = loop {
            let seq = self.seq.load(Ordering::Relaxed);
            if is_stable(seq)
                && self
                    .seq
                    .compare_exchange_weak(seq, bump(seq), Ordering::Acquire, Ordering::Relaxed)
                    .is_ok()
            {
                break seq;
            }
            spin_loop();
        };
        // No data store may become visible before the odd sequence.
        fence(Ordering::Release);
        for (word, v) in self.words.iter().zip(value) {
            word.store(v, Ordering::Relaxed);
        }
        // Even: the write is complete and the value is consistent.
        self.seq.store(bump(bump(start)), Ordering::Release);
    }
}
