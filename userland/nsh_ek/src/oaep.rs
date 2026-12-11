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

//! RSAES-OAEP encryption with SHA-256 and MGF1-SHA-256 (RFC 8017, 7.1.1)
//! to a 2048-bit modulus and the exponent 65537, the OAEP seed given by
//! the caller, so a registrar run can be reproduced from its inputs.

use alloc::vec::Vec;
use rsa::BoxedUint;
use sha2::{Digest, Sha256};

const K: usize = 256;
const H: usize = 32;

fn mgf1(seed: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len + H);
    let mut c: u32 = 0;
    while out.len() < len {
        out.extend_from_slice(
            &Sha256::new().chain_update(seed).chain_update(c.to_be_bytes()).finalize(),
        );
        c += 1;
    }
    out.truncate(len);
    out
}

/// `msg` (at most 190 bytes) encrypted to `n` under `label`.
pub fn oaep_encrypt(n: &[u8; K], label: &[u8], msg: &[u8], seed: &[u8; H]) -> Option<Vec<u8>> {
    if msg.len() > K - 2 * H - 2 {
        return None;
    }
    let mut db = Vec::with_capacity(K - H - 1);
    db.extend_from_slice(&Sha256::digest(label));
    db.resize(K - msg.len() - H - 2, 0);
    db.push(1);
    db.extend_from_slice(msg);
    db.iter_mut().zip(mgf1(seed, K - H - 1)).for_each(|(d, m)| *d ^= m);
    let mut ms = *seed;
    ms.iter_mut().zip(mgf1(&db, H)).for_each(|(s, m)| *s ^= m);
    let em = [&[0u8][..], &ms, &db].concat();
    let bits = (K * 8) as u32;
    let key = rsa::PublicKey::new(
        BoxedUint::from_be_slice(n, bits).ok()?,
        BoxedUint::from_be_slice(&[1, 0, 1], bits).ok()?,
    )
    .ok()?;
    let c = rsa::hazmat::rsa_encrypt(&key, &BoxedUint::from_be_slice(&em, bits).ok()?).ok()?;
    let mut out = c.to_be_bytes().to_vec();
    if out.len() > K {
        out.drain(..out.len() - K);
    }
    Some([alloc::vec![0u8; K - out.len()], out].concat())
}
