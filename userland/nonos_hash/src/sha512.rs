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

// FIPS 180-4 SHA-512, streaming, allocation-free. The hasher state is wiped
// with volatile writes on finalize and on drop because it absorbs seed and
// key material through HMAC and PBKDF2.

mod clear;
mod compress;
mod rounds;

use rounds::INITIAL_STATE;

#[cfg(test)]
pub(crate) mod wipe_test;

#[derive(Clone)]
/// A streaming SHA-512 state that clears its fields on drop.
pub struct Sha512 {
    state: [u64; 8],
    buffer: [u8; 128],
    buffer_len: usize,
    bit_len: u128,
}

impl Sha512 {
    /// Start a SHA-512 hash with the initial state.
    pub fn new() -> Self {
        Self { state: INITIAL_STATE, buffer: [0u8; 128], buffer_len: 0, bit_len: 0 }
    }

    /// Absorb bytes without allocating.
    pub fn update(&mut self, mut input: &[u8]) {
        self.bit_len = self.bit_len.wrapping_add((input.len() as u128) * 8);
        if self.buffer_len != 0 {
            let to_copy = core::cmp::min(128 - self.buffer_len, input.len());
            self.buffer[self.buffer_len..self.buffer_len + to_copy]
                .copy_from_slice(&input[..to_copy]);
            self.buffer_len += to_copy;
            input = &input[to_copy..];
            if self.buffer_len == 128 {
                let block = self.buffer;
                self.process_block(&block);
                self.buffer_len = 0;
            }
        }
        while input.len() >= 128 {
            let mut block = [0u8; 128];
            block.copy_from_slice(&input[..128]);
            self.process_block(&block);
            input = &input[128..];
        }
        if !input.is_empty() {
            self.buffer[..input.len()].copy_from_slice(input);
            self.buffer_len = input.len();
        }
    }

    /// Return the digest and wipe the state.
    pub fn finalize(mut self) -> [u8; 64] {
        /*
         * Tail padding: 0x80, zeros to 112 mod 128, then the 128-bit length.
         * The tail plus padding always fits in two blocks.
         */
        let mut pad = [0u8; 256];
        pad[..self.buffer_len].copy_from_slice(&self.buffer[..self.buffer_len]);
        pad[self.buffer_len] = 0x80;
        let blocks = if self.buffer_len + 1 + 16 <= 128 { 1 } else { 2 };
        let len_pos = blocks * 128 - 16;
        pad[len_pos..len_pos + 16].copy_from_slice(&self.bit_len.to_be_bytes());
        for i in 0..blocks {
            let mut block = [0u8; 128];
            block.copy_from_slice(&pad[i * 128..(i + 1) * 128]);
            self.process_block(&block);
        }
        crate::wipe::wipe(&mut pad);
        let mut out = [0u8; 64];
        for (i, &v) in self.state.iter().enumerate() {
            out[i * 8..(i + 1) * 8].copy_from_slice(&v.to_be_bytes());
        }
        self.clear();
        out
    }
}

impl Default for Sha512 {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Sha512 {
    fn drop(&mut self) {
        self.clear();
    }
}

/// Hash bytes in one call.
pub fn sha512(data: &[u8]) -> [u8; 64] {
    let mut h = Sha512::new();
    h.update(data);
    h.finalize()
}
