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

//! `Ctr64Be::apply`: encrypt the counter block, XOR it into each 16-byte chunk, then
//! bump the counter; the same call encrypts and decrypts.

use super::super::types::BLOCK_BYTES;
use super::types::Ctr64Be;

impl Ctr64Be {
    /// XOR the keystream into `data`. Encryption and decryption are the same.
    pub fn apply(&mut self, data: &mut [u8]) {
        for chunk in data.chunks_mut(BLOCK_BYTES) {
            let mut keystream = self.counter;
            self.cipher.encrypt_block(&mut keystream);
            for (byte, key) in chunk.iter_mut().zip(keystream.iter()) {
                *byte ^= key;
            }
            self.bump();
        }
    }
}
