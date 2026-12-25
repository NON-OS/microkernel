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

//! Heap the JavaScript of every page holds together.
//!
//! Each engine is bounded on its own (`Limits::memory`), but every tab
//! out of view keeps its engine, so ten tabs could each fill theirs.
//! Every block the engines take from the allocator is counted here and
//! none is given past `ALL_SCRIPTS`: past it the engine that asked gets
//! an out of memory exception in its own code, as past its own limit.
//! In the capsule the C allocator (`alloc_stubs`) takes and gives; the
//! hosted build uses the system's and never does.

use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Ceiling on the heap of every page's JavaScript together.
pub const ALL_SCRIPTS: usize = 48 * 1024 * 1024;

static HELD: AtomicUsize = AtomicUsize::new(0);

/// Bytes the JavaScript of every page holds now.
pub fn held() -> usize {
    HELD.load(Relaxed)
}

/// Count `n` more bytes, or refuse them when they would pass
/// `ALL_SCRIPTS`, counting nothing.
pub fn take(n: usize) -> bool {
    let now = held();
    match now.checked_add(n) {
        Some(sum) if sum <= ALL_SCRIPTS => {
            HELD.store(sum, Relaxed);
            true
        }
        _ => false,
    }
}

/// `n` bytes were given back.
pub fn give(n: usize) {
    HELD.store(held().saturating_sub(n), Relaxed);
}
