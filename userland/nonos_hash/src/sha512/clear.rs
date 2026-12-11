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

//! Wipe the SHA-512 state, buffer and length fields.

use core::sync::atomic::{compiler_fence, Ordering};

use super::Sha512;

impl Sha512 {
    /// Clear all state fields with volatile writes.
    pub(super) fn clear(&mut self) {
        for v in &mut self.state {
            /*
             * SAFETY: volatile write so the wipe of absorbed key material
             * cannot be optimized out.
             */
            unsafe { core::ptr::write_volatile(v, 0) };
        }
        crate::wipe::wipe(&mut self.buffer);
        /*
         * SAFETY: the length counter is aligned and exclusively borrowed.
         */
        unsafe { core::ptr::write_volatile(&mut self.bit_len, 0) };
        // SAFETY: the length field remains aligned and writable until drop ends.
        unsafe { core::ptr::write_volatile(&mut self.buffer_len, 0) };
        compiler_fence(Ordering::SeqCst);
    }
}
