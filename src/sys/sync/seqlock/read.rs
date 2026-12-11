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

//! `SeqLock::read`: copies the words between two sequence samples and
//! retries while a write is in progress or raced the copy, so no torn value
//! is returned.

use core::hint::spin_loop;
use core::sync::atomic::{fence, Ordering};

use super::pure::{is_stable, read_valid};
use super::state::SeqLock;

impl<const N: usize> SeqLock<N> {
    /// Read a consistent snapshot. The sequence is sampled before and after
    /// the copy; the read retries while a writer holds the lock or raced it,
    /// so a torn value is never returned.
    pub fn read(&self) -> [u64; N] {
        loop {
            let before = self.seq.load(Ordering::Acquire);
            if !is_stable(before) {
                spin_loop();
                continue;
            }
            let mut value = [0u64; N];
            for (out, word) in value.iter_mut().zip(&self.words) {
                *out = word.load(Ordering::Relaxed);
            }
            // The loads of the copy may not move below the second sample.
            fence(Ordering::Acquire);
            let after = self.seq.load(Ordering::Relaxed);
            if read_valid(before, after) {
                return value;
            }
            spin_loop();
        }
    }
}
