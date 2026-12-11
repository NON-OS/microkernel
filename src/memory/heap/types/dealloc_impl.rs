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

//! `dealloc_impl`, the free path behind `GlobalAlloc::dealloc`: checks the
//! `AllocationHeader` and canary, reports double frees or corruption instead
//! of freeing, and returns the padded block to its region.

use super::super::constants::MIN_ALIGNMENT;
use super::allocator::SecureHeapAllocator;
use super::header::{data_offset, AllocationHeader};
use core::alloc::Layout;
use core::mem;
use core::ptr;
use core::sync::atomic::Ordering;

/// Counterpart of `alloc_impl`.
///
/// # Safety
/// `ptr` came from `alloc_impl(layout)` on this allocator, with this layout,
/// and is not freed since: The contract of GlobalAlloc::dealloc, passed on.
#[allow(clippy::cast_ptr_alignment)]
pub(super) unsafe fn dealloc_impl(allocator: &SecureHeapAllocator, ptr: *mut u8, layout: Layout) {
    /*
     * SAFETY: by the contract `ptr` is the data pointer of alloc_impl for
     * `layout`, so the header before it and the canary at the header
     * canary_offset lie in its block (read only once the header checks out),
     * raw_ptr = ptr - offset is the block raw_alloc gave for the adjusted
     * layout rebuilt here, and raw_dealloc gets that block and layout back.
     */
    unsafe {
        if ptr.is_null() || !allocator.is_initialized() {
            return;
        }

        let align = layout.align().max(MIN_ALIGNMENT);
        let offset = data_offset(align);
        let raw_ptr = ptr.sub(offset);
        let header_ptr = ptr.sub(mem::size_of::<AllocationHeader>()) as *const AllocationHeader;

        let header = ptr::read_volatile(header_ptr);
        if !header.is_valid() || header.size != layout.size() {
            // Header is corrupt, already-freed, or freed with a mismatched
            // layout. Surface it rather than silently dropping the free: this
            // is the detector signal for double-free / heap corruption.
            crate::sys::serial::println(
                b"[HEAP-GUARD] invalid allocation header on free (double-free or corruption)",
            );
            return;
        }

        let canary_ptr = ptr.add(header.canary_offset) as *const u64;
        let canary = ptr::read_volatile(canary_ptr);
        if canary != allocator.canary_value {
            // The trailing redzone was overwritten: a write ran past the end of
            // this allocation. Report it; the block is intentionally not
            // returned to the free list so the corruptor cannot reuse it.
            crate::sys::serial::println(
                b"[HEAP-GUARD] redzone canary overwrite on free (heap buffer overflow)",
            );
            return;
        }

        #[cfg(feature = "heap-track")]
        crate::arch::run_without_interrupts(|| {
            allocator.allocated_ptrs.lock().remove(&(ptr as usize));
        });

        if super::super::manager::HEAP_ZERO_ON_FREE.load(Ordering::Relaxed) {
            ptr::write_bytes(ptr, 0, layout.size());
        }

        let total_size = offset + layout.size() + mem::size_of::<u64>();
        if let Ok(adjusted_layout) = Layout::from_size_align(total_size, align) {
            super::super::manager::HEAP_STATS.record_deallocation(layout.size());
            crate::arch::run_without_interrupts(|| allocator.raw_dealloc(raw_ptr, adjusted_layout));
        }
    }
}
