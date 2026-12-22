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

//! SHA3-256 and SHAKE-256 over the sponge: SHA3-256 cloneable and peekable
//! like the running digest of a relay hop, SHAKE-256 squeezed as far as the
//! caller needs.

use super::sponge::Sponge;

/// FIPS 202 domain separation, with the first padding bit folded in.
const SHA3_PAD: u8 = 0x06;
const SHAKE_PAD: u8 = 0x1f;

/// SHA3-256, cloneable and peekable like the SHA-1 a relay hop runs.
#[derive(Clone)]
pub struct Sha3_256 {
    sponge: Sponge,
}

impl Default for Sha3_256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha3_256 {
    pub fn new() -> Self {
        Self { sponge: Sponge::new() }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.sponge.absorb(data);
    }

    pub fn finish(mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        self.sponge.pad(SHA3_PAD);
        self.sponge.squeeze(&mut out);
        out
    }

    /// The digest of everything so far, leaving the running state as it is.
    pub fn peek(&self) -> [u8; 32] {
        self.clone().finish()
    }
}

/// SHAKE-256: absorb, then squeeze as many bytes as wanted.
pub struct Shake256 {
    sponge: Sponge,
    squeezing: bool,
}

impl Default for Shake256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Shake256 {
    pub fn new() -> Self {
        Self { sponge: Sponge::new(), squeezing: false }
    }

    /// Absorb more input. Nothing may be absorbed once squeezing has begun,
    /// and a call after that is ignored rather than corrupting the output.
    pub fn update(&mut self, data: &[u8]) {
        if !self.squeezing {
            self.sponge.absorb(data);
        }
    }

    /// The next `out.len()` bytes of output.
    pub fn squeeze(&mut self, out: &mut [u8]) {
        if !self.squeezing {
            self.sponge.pad(SHAKE_PAD);
            self.squeezing = true;
        }
        self.sponge.squeeze(out);
    }
}
