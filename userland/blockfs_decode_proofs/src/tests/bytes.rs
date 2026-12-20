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

//! Byte sources for the decoder tests: a seeded generator, so every run
//! reads the same bytes, and the reseal that writes a fresh digest over a
//! changed block, so a test reaches the check after the digest.

use crate::crypto::hash::blake3_hash;

/// A xorshift64 stream, seeded per test.
pub(super) struct Bytes(u64);

impl Bytes {
    pub(super) fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    pub(super) fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub(super) fn fill(&mut self, out: &mut [u8]) {
        out.iter_mut().for_each(|b| *b = self.next() as u8);
    }
}

/// Write the digest of `buf[..at]` at `at`, as an encoder would.
pub(super) fn reseal(buf: &mut [u8], at: usize) {
    let d = blake3_hash(&buf[..at]);
    buf[at..at + 32].copy_from_slice(&d);
}
