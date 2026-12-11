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

//! The bytes of a fuzz input placed so that the next byte is on a page the
//! process may not read: a read past the end faults, even from inline
//! assembly that AddressSanitizer does not see.

/// `bytes` at the end of a mapping whose next page is not readable.
pub struct Guarded<T> {
    base: *mut libc::c_void,
    len: usize,
    at: *const T,
    n: usize,
}

impl<T: Copy> Guarded<T> {
    pub fn new(items: &[T]) -> Guarded<T> {
        let page = 4096;
        let bytes = core::mem::size_of_val(items);
        let len = bytes.div_ceil(page) * page + page;
        // SAFETY: an anonymous private mapping of `len` bytes, no address asked.
        let base = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        assert_ne!(base, libc::MAP_FAILED, "mmap");
        let guard = base as usize + len - page;
        let start = (guard - bytes) as *mut T;
        // SAFETY: `start..guard` lies inside the writable mapping and holds
        // `items.len()` values of T; the guard page is the mapping.
        unsafe {
            core::ptr::copy_nonoverlapping(items.as_ptr(), start, items.len());
            assert_eq!(libc::mprotect(guard as *mut _, page, libc::PROT_NONE), 0, "mprotect");
        }
        Guarded { base, len, at: start, n: items.len() }
    }

    pub fn get(&self) -> &[T] {
        // SAFETY: `at` holds `n` initialised values, mapped until drop.
        unsafe { core::slice::from_raw_parts(self.at, self.n) }
    }
}

impl<T> Drop for Guarded<T> {
    fn drop(&mut self) {
        // SAFETY: `base..base + len` is the mapping `new` made.
        unsafe { libc::munmap(self.base, self.len) };
    }
}
