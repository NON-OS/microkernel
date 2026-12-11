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

//! The `GlobalAlloc` impl for `SecureHeapAllocator`, forwarding `alloc` and
//! `dealloc` to `alloc_impl` and `dealloc_impl`.

use super::alloc_impl::alloc_impl;
use super::allocator::SecureHeapAllocator;
use super::dealloc_impl::dealloc_impl;
use core::alloc::{GlobalAlloc, Layout};

// SAFETY: alloc returns null or a block of at least `layout` size and
// alignment that no other live allocation overlaps (alloc_impl over the
// regions' LockedHeaps), and dealloc takes back only what alloc gave, refusing
// a corrupt header or canary rather than freeing it.
unsafe impl GlobalAlloc for SecureHeapAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller of GlobalAlloc::alloc gives a nonzero-size layout,
        // which is the contract of alloc_impl.
        unsafe { alloc_impl(self, layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: The caller of GlobalAlloc::dealloc gives a pointer this
        // allocator returned for `layout`, not freed since: those of dealloc_impl.
        unsafe { dealloc_impl(self, ptr, layout) }
    }
}
