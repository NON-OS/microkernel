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

extern crate alloc;
use alloc::vec::Vec;

use crate::crypto::constant_time::volatile_fill;

use super::constants::ROUND_CONSTANTS;
use super::round::{chi, rho_pi, theta};

pub(crate) fn keccak_f(state: &mut [u64; 25]) {
    let mut round = 0;
    while round < ROUND_CONSTANTS.len() {
        theta(state);
        rho_pi(state);
        chi(state);
        state[0] ^= ROUND_CONSTANTS[round];
        round += 1;
    }
}

pub struct Keccak {
    state: [u64; 25],
    buffer: Vec<u8>,
    rate: usize,
    pub(crate) output_len: usize,
    suffix: u8,
}

impl Keccak {
    pub fn new(capacity: usize, output_len: usize, suffix: u8) -> Self {
        assert!(capacity <= 1600);
        assert!(capacity.is_multiple_of(8));

        Self {
            state: [0u64; 25],
            buffer: Vec::new(),
            rate: (1600 - capacity) / 8,
            output_len,
            suffix,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.buffer.extend_from_slice(data);
    }

    fn absorb(&mut self) {
        self.buffer.push(self.suffix);

        while !self.buffer.len().is_multiple_of(self.rate) {
            self.buffer.push(0);
        }

        if let Some(last) = self.buffer.last_mut() {
            *last |= 0x80;
        }

        for chunk in self.buffer.chunks_exact(self.rate) {
            for (i, &byte) in chunk.iter().enumerate() {
                let lane_idx = i / 8;
                let byte_idx = i % 8;
                let byte_shift = byte_idx * 8;
                self.state[lane_idx] ^= (byte as u64) << byte_shift;
            }

            keccak_f(&mut self.state);
        }
    }

    fn squeeze(&mut self) -> Vec<u8> {
        let mut output = Vec::with_capacity(self.output_len);
        let mut remaining = self.output_len;

        while remaining > 0 {
            let to_extract = core::cmp::min(remaining, self.rate);

            for i in 0..to_extract {
                let lane_idx = i / 8;
                let byte_idx = i % 8;
                let byte = (self.state[lane_idx] >> (byte_idx * 8)) as u8;
                output.push(byte);
            }

            remaining -= to_extract;

            if remaining > 0 {
                keccak_f(&mut self.state);
            }
        }

        output
    }

    pub fn finalize(mut self) -> Vec<u8> {
        self.absorb();
        self.squeeze()
    }
}

impl Drop for Keccak {
    fn drop(&mut self) {
        volatile_fill(&mut self.state, 0);
        volatile_fill(&mut self.buffer, 0);
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}
