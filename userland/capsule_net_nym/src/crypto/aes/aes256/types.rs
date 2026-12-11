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

//! `Aes256` and its sizes (32-byte key, 14 rounds, 60 schedule words); `Drop` zeroes
//! the round keys with volatile stores.

pub const KEY_BYTES: usize = 32;
pub(super) const ROUNDS: usize = 14;
pub(super) const NK: usize = 8;
pub(super) const EXPANDED_WORDS: usize = 4 * (ROUNDS + 1);

pub struct Aes256 {
    pub(super) round_keys: [u32; EXPANDED_WORDS],
}

impl Drop for Aes256 {
    fn drop(&mut self) {
        for word in self.round_keys.iter_mut() {
            // SAFETY: `word` is a `&mut` element of a buffer this call holds
            // mutably, valid and unaliased; raw only so the store is volatile.
            unsafe { core::ptr::write_volatile(word, 0) };
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}
