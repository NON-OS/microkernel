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

//! The per-record inputs of the AEAD: the kernel algorithm of the suite,
//! the nonce for the sequence number, and the additional data.

use super::super::constants::{SUITE_CHACHA20, VERSION};
use super::Direction;

/// The kernel AEAD call algorithm numbers.
const ALGO_CHACHA20_POLY1305: u64 = 0;
const ALGO_AES256_GCM: u64 = 1;

impl Direction {
    pub(super) fn algo(&self) -> u64 {
        if self.suite == SUITE_CHACHA20 {
            ALGO_CHACHA20_POLY1305
        } else {
            ALGO_AES256_GCM
        }
    }

    /// The nonce for sequence number `seq`, and for AES-GCM the explicit
    /// part that goes on the wire.
    pub(super) fn nonce(&self, explicit: Option<[u8; 8]>) -> [u8; 12] {
        let seq = self.seq.to_be_bytes();
        let mut nonce = self.iv;
        if self.suite == SUITE_CHACHA20 {
            for (n, s) in nonce[4..].iter_mut().zip(seq.iter()) {
                *n ^= s;
            }
        } else {
            nonce[4..].copy_from_slice(&explicit.unwrap_or(seq));
        }
        nonce
    }

    /// The additional data: sequence number, type, version, plaintext length.
    pub(super) fn aad(&self, kind: u8, len: usize) -> [u8; 13] {
        let mut aad = [0u8; 13];
        aad[..8].copy_from_slice(&self.seq.to_be_bytes());
        aad[8] = kind;
        aad[9..11].copy_from_slice(&VERSION.to_be_bytes());
        aad[11..].copy_from_slice(&(len as u16).to_be_bytes());
        aad
    }
}
