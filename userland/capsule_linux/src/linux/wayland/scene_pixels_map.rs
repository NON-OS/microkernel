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

//! The pages the pixels of a window are kept in (scene_pixels.rs): asked of the
//! kernel whole and given back whole, never the heap of the family.

use nonos_libc::{slice::service::mmap_fresh, mk_munmap};

const PROT_READ_WRITE: i32 = 0x3;
const MAP_PRIVATE_ANON: i32 = 0x22;

/// `len` bytes of zeroed pages: where they start, or None when the kernel
/// gives none.
pub fn map(len: usize) -> Option<usize> {
    let at = mmap_fresh(len, (PROT_READ_WRITE) as u32).unwrap_or_else(|e| e as *mut u8);
    let at = at as isize;
    (at > 0).then_some(at as usize)
}

/// The `len` bytes `map` gave at `at`, unmapped.
pub fn unmap(at: usize, len: usize) {
    let _ = mk_munmap(at as *mut u8, len);
}
