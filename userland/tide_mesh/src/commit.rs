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

//! A commitment to one digit of the code. A side commits to its digit
//! under a fresh nonce, HMAC-SHA-512 keyed with the commit key of the
//! pair, and opens it by sending the nonce. The side, the round and the
//! digit are all under the HMAC: a commitment sent back to its maker, or
//! kept for another round, opens to nothing.

use nonos_hash::HmacSha512;
use nsh_crypto::Secret;

use crate::MeshError;

/// The side that shows the code, and the side it is typed on.
pub const SHOWS: u8 = 0xA5;
pub const TYPES: u8 = 0x5A;

pub fn commit(key: &Secret<32>, side: u8, round: u8, digit: u8, nonce: &[u8; 32]) -> [u8; 32] {
    let mut mac = HmacSha512::new(key.expose());
    mac.update(&[side, round, digit]);
    mac.update(nonce);
    half(mac.finalize())
}

/// The nonce of a round, from the nonce seed of this side.
pub fn nonce(seed: &Secret<32>, round: u8) -> [u8; 32] {
    let mut mac = HmacSha512::new(seed.expose());
    mac.update(&[round]);
    half(mac.finalize())
}

/// Whether `opened` opens `given` to the digit of `(side, round, digit)`.
pub fn proved(
    key: &Secret<32>,
    (side, round, digit): (u8, u8, u8),
    opened: &[u8; 32],
    given: &[u8; 32],
) -> Result<(), MeshError> {
    match same(&commit(key, side, round, digit, opened), given) {
        true => Ok(()),
        false => Err(MeshError::Code),
    }
}

/// Whether two commitments are the same, in time that does not depend on
/// where they differ.
fn same(a: &[u8; 32], b: &[u8; 32]) -> bool {
    a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

fn half(whole: [u8; 64]) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(&whole[..32]);
    out
}
