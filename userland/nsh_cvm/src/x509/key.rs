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

//! Subject keys: RSA, P-384 and P-256, and which signature each verifies.

use super::is_pss_sha384;
use super::sig::{ecdsa_der, ecdsa_der32, verify_p256, verify_p384};
use super::sig::{verify_pkcs1_sha256, verify_pss_sha384};
use crate::der::{unsigned, Der, INTEGER, NULL, OID, SEQUENCE};
use alloc::vec::Vec;
use sha2::{Digest, Sha256, Sha384};

/// 1.2.840.113549.1.1.1, rsaEncryption.
const RSA: [u8; 9] = [0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01];
/// 1.2.840.10045.2.1, id-ecPublicKey.
const EC: [u8; 7] = [0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01];
/// 1.3.132.0.34, secp384r1.
const P384: [u8; 5] = [0x2b, 0x81, 0x04, 0x00, 0x22];
/// 1.2.840.10045.3.1.7, prime256v1.
const P256: [u8; 8] = [0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07];

#[derive(Clone, Copy)]
pub enum Key<'a> {
    /// The modulus and the public exponent, big-endian, no sign byte.
    Rsa {
        n: &'a [u8],
        e: &'a [u8],
    },
    /// The uncompressed point, 0x04 then x then y.
    P384(&'a [u8; 97]),
    P256(&'a [u8; 65]),
}

/// The key in the content of a SubjectPublicKeyInfo.
pub(super) fn read(spki: &[u8]) -> Option<Key<'_>> {
    let mut d = Der::new(spki);
    let mut alg = d.inner(SEQUENCE)?;
    let bits = d.bits()?;
    if !d.is_empty() {
        return None;
    }
    let oid = alg.body(OID)?;
    if oid == RSA {
        alg.body(NULL)?;
        let mut top = Der::new(bits);
        let mut rsa = top.inner(SEQUENCE)?;
        let (n, e) = (unsigned(rsa.body(INTEGER)?)?, unsigned(rsa.body(INTEGER)?)?);
        let ok = top.is_empty() && rsa.is_empty() && (256..=512).contains(&n.len());
        return (ok && e.len() <= 4).then_some(Key::Rsa { n, e });
    }
    let curve = if oid == EC { alg.body(OID)? } else { return None };
    match (alg.is_empty(), curve) {
        (true, c) if c == P384 => Some(Key::P384(bits.try_into().ok()?)),
        (true, c) if c == P256 => Some(Key::P256(bits.try_into().ok()?)),
        _ => None,
    }
}

impl Key<'_> {
    /// Whether this key signed `tbs` with signature `sig` under `alg`.
    pub fn verifies(&self, alg: &[u8], tbs: &[u8], sig: &[u8]) -> bool {
        match self {
            Key::Rsa { n, e } if is_pss_sha384(alg) => verify_pss_sha384(n, e, tbs, sig),
            Key::Rsa { n, e } => alg == super::RSA_SHA256 && verify_pkcs1_sha256(n, e, tbs, sig),
            Key::P384(q) => {
                let Some((r, s)) = ecdsa_der(sig) else { return false };
                ecdsa_digest(alg, tbs).is_some_and(|d| verify_p384(q, &d, &r, &s))
            }
            Key::P256(q) => {
                let Some((r, s)) = ecdsa_der32(sig) else { return false };
                ecdsa_digest(alg, tbs).is_some_and(|d| verify_p256(q, &d, &r, &s))
            }
        }
    }
}

/// The digest an ECDSA AlgorithmIdentifier names, over `tbs`.
fn ecdsa_digest(alg: &[u8], tbs: &[u8]) -> Option<Vec<u8>> {
    match alg {
        a if a == super::ECDSA_SHA256 => Some(Sha256::digest(tbs).to_vec()),
        a if a == super::ECDSA_SHA384 => Some(Sha384::digest(tbs).to_vec()),
        _ => None,
    }
}
