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

//! `malloc`, `free` and `exit` for PQClean, through the kernel global
//! allocator and serial sink. PQClean does not care how `malloc` rounds up
//! its request, only that `free` can recover the original size, so every
//! block starts with a `usize` length prefix.

use alloc::alloc::{alloc, dealloc, Layout};

const PREFIX: usize = core::mem::size_of::<usize>();
// Every block is aligned to 8, so its usize prefix is aligned on every target.
const _: () = assert!(core::mem::align_of::<usize>() <= 8);

/// The layout of a block holding `size` bytes after its prefix, or none
/// when the total overflows. The align of 8 is what the prefix needs.
fn block(size: usize) -> Option<Layout> {
    Layout::from_size_align(size.checked_add(PREFIX)?, 8).ok()
}

#[no_mangle]
pub(super) extern "C" fn nonos_malloc(size: usize) -> *mut u8 {
    let Some(layout) = block(size).filter(|_| size != 0) else {
        return core::ptr::null_mut();
    };
    // SAFETY: `layout` has a non-zero size (at least PREFIX).
    let raw = unsafe { alloc(layout) };
    if raw.is_null() {
        return raw;
    }
    // SAFETY: `raw` is a fresh block of PREFIX + size bytes aligned to 8,
    // so the usize prefix store is in bounds and aligned, and the pointer
    // past it stays inside the block.
    unsafe {
        raw.cast::<usize>().write(size);
        raw.add(PREFIX)
    }
}

/// # Safety
/// `ptr` is null or a pointer `nonos_malloc` returned and not yet freed.
#[no_mangle]
pub(super) unsafe extern "C" fn nonos_free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: per the contract `ptr` is PREFIX bytes into a block
    // nonos_malloc made, so the prefix lies just before it, aligned to 8,
    // and still holds the size it was asked for.
    let (raw, size) = unsafe {
        let raw = ptr.sub(PREFIX);
        (raw, raw.cast::<usize>().read())
    };
    if let Some(layout) = block(size) {
        // SAFETY: `raw` came from `alloc` with this same layout, rebuilt
        // from the stored size, and is freed once (the contract).
        unsafe { dealloc(raw, layout) }
    }
}

#[no_mangle]
pub(super) extern "C" fn nonos_panic() -> ! {
    crate::sys::serial::println(b"[FATAL] PQClean fatal error");
    crate::boot::panic::fatal()
}
