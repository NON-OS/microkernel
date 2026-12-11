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

//! Public key files as the build of the stage reads them
//! (nonos-bootloader/build_trust/public_key.rs): the raw key, or the key
//! tools' envelope of `NONOSPK1`, the algorithm (1 Ed25519, 3 ML-DSA-65),
//! a big-endian length, then the key.

use nonos_mldsa65::PUBLIC_LEN;

const ALG_ED25519: u8 = 0x01;
const ALG_MLDSA65: u8 = 0x03;

fn unwrap(data: &[u8], alg: u8, len: usize) -> Option<&[u8]> {
    let enveloped = data.len() == 11 + len
        && data[..8] == *b"NONOSPK1"
        && data[8] == alg
        && usize::from(u16::from_be_bytes([data[9], data[10]])) == len;
    if enveloped {
        Some(&data[11..])
    } else if data.len() == len {
        Some(data)
    } else {
        None
    }
}

/// A 32-byte Ed25519 public key, raw or enveloped.
pub fn ed25519(data: &[u8]) -> Option<[u8; 32]> {
    unwrap(data, ALG_ED25519, 32)?.try_into().ok()
}

/// An ML-DSA-65 public key, raw or enveloped (1963 bytes enveloped).
pub fn mldsa65(data: &[u8]) -> Option<Box<[u8; PUBLIC_LEN]>> {
    let key: [u8; PUBLIC_LEN] = unwrap(data, ALG_MLDSA65, PUBLIC_LEN)?.try_into().ok()?;
    Some(Box::new(key))
}

/// The id of the loader for an Ed25519 key (crypto/ed25519 key ids).
pub fn ed25519_id(key: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key("NONOS:KEYID:ED25519:v1");
    h.update(key);
    *h.finalize().as_bytes()
}
