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

//! Scrubbing a buffer of secrets: one volatile store per element, so the
//! compiler cannot drop stores to a buffer it can see is never read again,
//! then a fence so no later code is moved above them. The keyring every
//! scrub goes through here; this is its one unsafe block for it.

use core::sync::atomic::{compiler_fence, Ordering};

/// Every element of `buf` set to its default (zero for the integers it is
/// used on), volatile.
pub(crate) fn wipe<T: Copy + Default>(buf: &mut [T]) {
    for x in buf.iter_mut() {
        // SAFETY: `x` is a `&mut T` into `buf`, which this call holds
        // mutably, so the pointer is valid, aligned and unaliased for the
        // write; it is raw only so the store is volatile.
        unsafe { core::ptr::write_volatile(x, T::default()) };
    }
    compiler_fence(Ordering::SeqCst);
}
