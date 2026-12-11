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

//! The signatures the vendor chains use: RSASSA-PSS with SHA-384 over a
//! 2048 to 4096-bit modulus (RFC 8017, 8.1.2), and ECDSA over P-384 with
//! SHA-384 and over P-256 with SHA-256 (FIPS 186-5, 6.4.2).

use crate::der::{unsigned, Der, INTEGER, SEQUENCE};
use p384::ecdsa::signature::hazmat::PrehashVerifier;
use rsa::signature::Verifier;
use sha2::Sha384;

/// RSASSA-PSS, SHA-384, MGF1 with SHA-384, a 48-byte salt.
pub fn verify_pss_sha384(n: &[u8], e: &[u8], msg: &[u8], sig: &[u8]) -> bool {
    let bits = (n.len() * 8) as u32;
    let (Ok(n), Ok(e)) =
        (rsa::BoxedUint::from_be_slice(n, bits), rsa::BoxedUint::from_be_slice(e, bits))
    else {
        return false;
    };
    let Ok(key) = rsa::PublicKey::new(n, e) else { return false };
    let Ok(sig) = rsa::pss::Signature::try_from(sig) else { return false };
    rsa::pss::VerifyingKey::<Sha384>::new_with_salt_len(key, 48).verify(msg, &sig).is_ok()
}

/// RSASSA-PKCS1-v1_5 with SHA-256 (RFC 8017, 8.2.2).
pub fn verify_pkcs1_sha256(n: &[u8], e: &[u8], msg: &[u8], sig: &[u8]) -> bool {
    use rsa::signature::Verifier as _;
    let bits = (n.len() * 8) as u32;
    let (Ok(n), Ok(e)) =
        (rsa::BoxedUint::from_be_slice(n, bits), rsa::BoxedUint::from_be_slice(e, bits))
    else {
        return false;
    };
    let Ok(key) = rsa::PublicKey::new(n, e) else { return false };
    let Ok(sig) = rsa::pkcs1v15::Signature::try_from(sig) else { return false };
    rsa::pkcs1v15::VerifyingKey::<sha2::Sha256>::new(key).verify(msg, &sig).is_ok()
}

/// ECDSA over P-384 of a SHA-256 or SHA-384 digest; r and s big-endian.
pub fn verify_p384(q: &[u8; 97], digest: &[u8], r: &[u8; 48], s: &[u8; 48]) -> bool {
    let Ok(key) = p384::ecdsa::VerifyingKey::from_sec1_bytes(q) else { return false };
    let Ok(sig) = p384::ecdsa::Signature::from_scalars(*r, *s) else { return false };
    key.verify_prehash(digest, &sig).is_ok()
}

/// ECDSA over P-256 of a SHA-256 or SHA-384 digest; r and s big-endian.
pub fn verify_p256(q: &[u8; 65], digest: &[u8], r: &[u8; 32], s: &[u8; 32]) -> bool {
    let Ok(key) = p256::ecdsa::VerifyingKey::from_sec1_bytes(q) else { return false };
    let Ok(sig) = p256::ecdsa::Signature::from_scalars(*r, *s) else { return false };
    key.verify_prehash(digest, &sig).is_ok()
}

/// An ECDSA-Sig-Value (RFC 5758, 3.2): two INTEGERs, each at most 48 bytes.
pub(super) fn ecdsa_der(sig: &[u8]) -> Option<([u8; 48], [u8; 48])> {
    let mut top = Der::new(sig);
    let mut seq = top.inner(SEQUENCE)?;
    let (r, s) = (unsigned(seq.body(INTEGER)?)?, unsigned(seq.body(INTEGER)?)?);
    if !top.is_empty() || !seq.is_empty() || r.len() > 48 || s.len() > 48 {
        return None;
    }
    let (mut rr, mut ss) = ([0u8; 48], [0u8; 48]);
    rr[48 - r.len()..].copy_from_slice(r);
    ss[48 - s.len()..].copy_from_slice(s);
    Some((rr, ss))
}

/// An ECDSA-Sig-Value whose r and s each fit 32 bytes, as P-256 needs.
pub(super) fn ecdsa_der32(sig: &[u8]) -> Option<([u8; 32], [u8; 32])> {
    let (r, s) = ecdsa_der(sig)?;
    if r[..16] != [0; 16] || s[..16] != [0; 16] {
        return None;
    }
    Some((r[16..].try_into().ok()?, s[16..].try_into().ok()?))
}
