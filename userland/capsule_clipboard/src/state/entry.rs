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

use alloc::vec::Vec;

pub struct Entry {
    pub content_type: u32,
    pub data: Vec<u8>,
}

/*
 * Whatever was copied may be a password or a wallet's words: an entry's
 * bytes are wiped when it goes, evicted, replaced, cleared or expired, not
 * left in freed heap.
 */
impl Drop for Entry {
    fn drop(&mut self) {
        wipe(&mut self.data);
    }
}

/// Zero `bytes` with writes the compiler may not drop.
pub fn wipe(bytes: &mut [u8]) {
    for b in bytes.iter_mut() {
        // SAFETY: `b` is a valid, aligned, exclusive reference.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}

impl Entry {
    pub fn len(&self) -> usize {
        self.data.len()
    }
}
