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

//! Zeroing secrets so the optimiser cannot drop the stores.

pub fn wipe(bytes: &mut [u8]) {
    for byte in bytes.iter_mut() {
        /* SAFETY: `byte` comes from `iter_mut` over the caller `&mut [u8]`,
         * so it is valid, aligned and exclusive for this one-byte store.
         * Volatile so the optimiser cannot drop a store to memory that is
         * not read again: that is what keeps a key from outliving its use. */
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}

/// A secret held on the stack, wiped when it goes out of scope by any path,
/// an early return included.
pub struct Wiped<const N: usize>(pub [u8; N]);

impl<const N: usize> Drop for Wiped<N> {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}
