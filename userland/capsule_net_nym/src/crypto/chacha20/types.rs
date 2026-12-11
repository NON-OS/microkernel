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

//! `ChaCha20` and its sizes (32-byte key, 12-byte nonce, 64-byte block, "expand
//! 32-byte k" constants); `Drop` zeroes the state with volatile stores.

pub const KEY_BYTES: usize = 32;
pub const NONCE_BYTES: usize = 12;
pub(super) const BLOCK_BYTES: usize = 64;
pub(super) const CONSTANTS: [u32; 4] = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];

pub struct ChaCha20 {
    pub(super) state: [u32; 16],
}

impl Drop for ChaCha20 {
    fn drop(&mut self) {
        for word in self.state.iter_mut() {
            // SAFETY: `word` is a `&mut` element of a buffer this call holds
            // mutably, valid and unaliased; raw only so the store is volatile.
            unsafe { core::ptr::write_volatile(word, 0) };
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}
