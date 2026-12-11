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

//! `SeqLock<N>`: a sequence lock over `N` atomic words; readers never block
//! and retry on a concurrent write, and writers exclude each other through
//! the sequence.

use core::sync::atomic::{AtomicU32, AtomicU64};

/// A sequence lock over `N` words of read-mostly data. Readers never block
/// and retry while a write is in flight; writers take the lock from one
/// another through the sequence itself, so any number may call `write`.
///
/// The data is atomic words, read and written with relaxed atomics under the
/// sequence ordering, so a reader racing a writer reads stale or new words
/// and never performs a data race; `read_valid` then throws such a copy away.
/// The lock held a plain `T` before, copied and stored non-atomically, which
/// is a data race in the memory model of Rust (NKA-2026-038).
pub struct SeqLock<const N: usize> {
    pub(super) seq: AtomicU32,
    pub(super) words: [AtomicU64; N],
}
