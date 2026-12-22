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

//! The Keccak sponge at the rate of SHA3-256 and SHAKE-256, its state
//! wiped when dropped (hashes.rs has the two instances).

use super::permute::keccak_f;

/// Both instances have capacity 512, so rate 136 bytes.
const RATE: usize = 136;

#[derive(Clone)]
pub(super) struct Sponge {
    state: [u64; 25],
    /// Bytes absorbed into the current block, or squeezed out of it.
    at: usize,
}

impl Sponge {
    pub(super) fn new() -> Self {
        Self { state: [0u64; 25], at: 0 }
    }

    pub(super) fn xor_byte(&mut self, index: usize, byte: u8) {
        self.state[index / 8] ^= (byte as u64) << (8 * (index % 8));
    }

    pub(super) fn absorb(&mut self, data: &[u8]) {
        for byte in data {
            self.xor_byte(self.at, *byte);
            self.at += 1;
            if self.at == RATE {
                keccak_f(&mut self.state);
                self.at = 0;
            }
        }
    }

    /// Pad and permute; afterwards `at` counts bytes squeezed from the block.
    pub(super) fn pad(&mut self, domain: u8) {
        self.xor_byte(self.at, domain);
        self.xor_byte(RATE - 1, 0x80);
        keccak_f(&mut self.state);
        self.at = 0;
    }

    pub(super) fn squeeze(&mut self, out: &mut [u8]) {
        for slot in out.iter_mut() {
            if self.at == RATE {
                keccak_f(&mut self.state);
                self.at = 0;
            }
            *slot = (self.state[self.at / 8] >> (8 * (self.at % 8))) as u8;
            self.at += 1;
        }
    }
}

impl Drop for Sponge {
    fn drop(&mut self) {
        for lane in self.state.iter_mut() {
            /*
             * SAFETY: `lane` comes from `iter_mut` over `self.state`, so it
             * is a valid, aligned, exclusive `&mut u64` for this store, and
             * `drop` holds `&mut self`, so nothing else reads the sponge.
             * Volatile because the state has absorbed key material
             * (descriptor secrets, hs-ntor inputs) and a plain store into a
             * value being dropped may be removed.
             */
            unsafe { core::ptr::write_volatile(lane, 0) };
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}
