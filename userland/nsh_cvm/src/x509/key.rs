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

//! Subject keys and the two signatures the vendor chains use: RSASSA-PSS
//! with SHA-384 over a 2048 to 4096-bit modulus (RFC 8017, 8.1.2), and
//! ECDSA over P-384 with SHA-384 (FIPS 186-5, 6.4.2).

use super::is_pss_sha384;
use crate::der::{unsigned, Der, INTEGER, NULL, OID, SEQUENCE};
use p384::ecdsa::signature::hazmat::PrehashVerifier;
use rsa::signature::Verifier;
use sha2::{Digest, Sha384};

/// 1.2.840.113549.1.1.1, rsaEncryption.
const RSA: [u8; 9] = [0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01];
/// 1.2.840.10045.2.1, id-ecPublicKey.
const EC: [u8; 7] = [0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01];
/// 1.3.132.0.34, secp384r1.
const P384: [u8; 5] = [0x2b, 0x81, 0x04, 0x00, 0x22];

#[derive(Clone, Copy)]
pub enum Key<'a> {
    /// The modulus and the public exponent, big-endian, no sign byte.
    Rsa { n: &'a [u8], e: &'a [u8] },
    /// The uncompressed point, 0x04 then x then y.
    P384(&'a [u8; 97]),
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
    if oid == EC && alg.body(OID)? == P384 && alg.is_empty() {
        return Some(Key::P384(bits.try_into().ok()?));
    }
    None
}

impl Key<'_> {
    /// Whether this key signed `tbs` with signature `sig` under `alg`.
    pub fn verifies(&self, alg: &[u8], tbs: &[u8], sig: &[u8]) -> bool {
        match self {
            Key::Rsa { n, e } => is_pss_sha384(alg) && verify_pss_sha384(n, e, tbs, sig),
            Key::P384(q) => {
                let Some((r, s)) = ecdsa_der(sig) else { return false };
                alg == super::ECDSA_SHA384 && verify_p384(q, &Sha384::digest(tbs).into(), &r, &s)
            }
        }
    }
}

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

/// ECDSA over P-384 of a SHA-384 digest; r and s big-endian, 48 bytes each.
pub fn verify_p384(q: &[u8; 97], digest: &[u8; 48], r: &[u8; 48], s: &[u8; 48]) -> bool {
    let Ok(key) = p384::ecdsa::VerifyingKey::from_sec1_bytes(q) else { return false };
    let Ok(sig) = p384::ecdsa::Signature::from_scalars(*r, *s) else { return false };
    key.verify_prehash(digest, &sig).is_ok()
}

/// An ECDSA-Sig-Value (RFC 5758, 3.2): two INTEGERs, each at most 48 bytes.
fn ecdsa_der(sig: &[u8]) -> Option<([u8; 48], [u8; 48])> {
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
