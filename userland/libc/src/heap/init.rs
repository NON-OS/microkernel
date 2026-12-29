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

use core::sync::atomic::{AtomicBool, Ordering};

use super::allocator::ALLOCATOR;
pub use super::error::HeapError;
use super::span;

/// The heap every capsule gets unless it asks for more (`init_sized`): what
/// a driver that holds large buffers sizes them against.
pub const INITIAL_HEAP_SIZE: usize = 16 * 1024 * 1024;

static INITIALIZED: AtomicBool = AtomicBool::new(false);
/// Set once the allocator holds its first region.
static BOUND: AtomicBool = AtomicBool::new(false);

/// Bind the global allocator to the default 16 MiB region. One-shot: the
/// first call locks initialisation; subsequent calls return
/// `AlreadyInitialized`. On `mk_mmap` failure the flag is released for retry.
pub fn init() -> Result<(), HeapError> {
    init_sized(INITIAL_HEAP_SIZE)
}

/// Whether the heap is bound.
pub(super) fn bound_yet() -> bool {
    BOUND.load(Ordering::Acquire)
}

/// Bind the global allocator to a heap that may grow to `bytes`: FLOOR of it
/// mapped now (all of it when smaller), the rest only as blocks need it
/// (growth.rs). A memory-hungry capsule (the browser, the prover) calls this
/// from its entry point with a larger cap before the skeleton default
/// `init`, which then sees `AlreadyInitialized` and proceeds.
pub fn init_sized(bytes: usize) -> Result<(), HeapError> {
    init_from(bytes.min(super::growth::FLOOR), bytes)
}

/// The same heap of `bytes` at most, with only `first` of it mapped now
/// (all of it when smaller): for a capsule refused its usual start, which
/// asks again with less rather than end. A refused first map is asked
/// again at half, down to `start::LEAST` (start.rs), before it fails.
pub fn init_from(first: usize, bytes: usize) -> Result<(), HeapError> {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return Err(HeapError::AlreadyInitialized);
    }
    let floor = first.min(bytes);
    let Some((base, floor)) = super::start::first_map(floor, span::map) else {
        INITIALIZED.store(false, Ordering::SeqCst);
        return Err(HeapError::MmapFailed);
    };
    /* SAFETY: ZeroOnFree::init wants `floor` at `base` writable, unaliased
     * and living the whole run. span::map returned fresh private anonymous
     * memory (PROT read|write) of exactly `floor`, each piece checked to
     * follow the last; nothing else holds a pointer into it, and no page
     * the allocator may hand out is unmapped (grow gives back only a piece
     * it could not add; park.rs unmaps only runs it holds as blocks, and
     * maps them again before it frees them). The INITIALIZED swap above
     * makes this the one init. */
    unsafe {
        ALLOCATOR.init(base, floor);
    }
    super::growth::bound(floor, bytes);
    super::stats::sized(bytes, floor);
    BOUND.store(true, Ordering::Release);
    Ok(())
}
