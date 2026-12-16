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

//! The key derivation functions of TPM 2.0 (TCG, "TPM 2.0 Library, Part 1:
//! Architecture", 11.4.10): KDFa, the counter-mode HMAC KDF of SP 800-108,
//! and KDFe, the one-step hash KDF of SP 800-56A. SHA-256 only, as the EK
//! templates name it. Each label is written with its terminating zero.

use alloc::vec::Vec;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

/// KDFa(SHA-256, key, label, context_u, context_v, bits).
pub fn kdfa(key: &[u8], label: &[u8], u: &[u8], v: &[u8], bits: u32) -> Vec<u8> {
    let want = (bits as usize).div_ceil(8);
    let mut out = Vec::with_capacity(want + 32);
    let mut i: u32 = 0;
    while out.len() < want {
        i += 1;
        let mut m = keyed(key);
        m.update(&i.to_be_bytes());
        m.update(label);
        m.update(&[0]);
        m.update(u);
        m.update(v);
        m.update(&bits.to_be_bytes());
        out.extend_from_slice(&m.finalize().into_bytes());
    }
    out.truncate(want);
    out
}

/// KDFe(SHA-256, z, label, party_u, party_v, bits).
pub fn kdfe(z: &[u8], label: &[u8], u: &[u8], v: &[u8], bits: u32) -> Vec<u8> {
    let want = (bits as usize).div_ceil(8);
    let mut out = Vec::with_capacity(want + 32);
    let mut i: u32 = 0;
    while out.len() < want {
        i += 1;
        let mut h = Sha256::new();
        h.update(i.to_be_bytes());
        h.update(z);
        h.update(label);
        h.update([0]);
        h.update(u);
        h.update(v);
        out.extend_from_slice(&h.finalize());
    }
    out.truncate(want);
    out
}

/// HMAC-SHA-256 over the parts in order.
pub fn hmac(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut m = keyed(key);
    parts.iter().for_each(|p| m.update(p));
    m.finalize().into_bytes().into()
}

/// HMAC keyed as RFC 2104 keys it: a key longer than the 64-byte block is
/// hashed first, a shorter one zero padded. new_from_slice does the same,
/// but behind a Result that never fails.
fn keyed(key: &[u8]) -> Hmac<Sha256> {
    let mut block = [0u8; 64];
    if key.len() > block.len() {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    <Hmac<Sha256> as KeyInit>::new(&block.into())
}
