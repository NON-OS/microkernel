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

//! `SeqLock::new`: the const constructor storing the initial words with the
//! sequence at zero.

use core::sync::atomic::{AtomicU32, AtomicU64};

use super::state::SeqLock;

impl<const N: usize> SeqLock<N> {
    /// Create a seqlock holding `value`, with the sequence at zero (stable).
    pub const fn new(value: [u64; N]) -> Self {
        let mut words = [const { AtomicU64::new(0) }; N];
        let mut i = 0;
        while i < N {
            words[i] = AtomicU64::new(value[i]);
            i += 1;
        }
        Self { seq: AtomicU32::new(0), words }
    }
}
