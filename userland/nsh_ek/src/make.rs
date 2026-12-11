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

//! TPM2_MakeCredential, as a registrar runs it off the TPM (TPM 2.0 Part 1,
//! 24.4; Part 3, 12.6). A seed is shared with the EK: sealed to it with
//! RSA-OAEP under the label `IDENTITY`, or agreed with it by ECDH and KDFe.
//! From the seed and the AK name come an AES-128 key, which encrypts the
//! credential in CFB mode, and an HMAC key, which binds the result to the
//! name. Only a TPM holding that EK, with that AK loaded, recovers it.

use crate::kdf::{hmac, kdfa, kdfe};
use crate::oaep::oaep_encrypt;
use crate::public::EkPublic;
use aes::cipher::KeyIvInit;
use alloc::vec::Vec;
use p256::elliptic_curve::ff::{Field, PrimeField};
use p256::elliptic_curve::sec1::{FromSec1Point, ToSec1Point};
use p256::{AffinePoint, ProjectivePoint, Scalar, Sec1Point};

/// The bodies of TPM2B_ID_OBJECT and TPM2B_ENCRYPTED_SECRET, as
/// TPM2_ActivateCredential takes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credential {
    pub blob: Vec<u8>,
    pub secret: Vec<u8>,
}

/// The most credential bytes: a SHA-256 TPM2B_DIGEST.
pub const MAX_CREDENTIAL: usize = 32;

/// The seed and the encrypted secret for `ek`. `random` is 64 fresh bytes:
/// for RSA the seed then the OAEP seed; for ECC the ephemeral scalar, the
/// rest unused. None when the scalar is not in range, so the caller draws
/// again.
fn seed(ek: &EkPublic, random: &[u8; 64]) -> Option<([u8; 32], Vec<u8>)> {
    match ek {
        EkPublic::Rsa(n) => {
            let s: [u8; 32] = random[..32].try_into().ok()?;
            let o: [u8; 32] = random[32..].try_into().ok()?;
            Some((s, oaep_encrypt(n, b"IDENTITY\0", &s, &o)?))
        }
        EkPublic::Ecc(x, y) => {
            let q = Sec1Point::from_affine_coordinates(x.into(), y.into(), false);
            let q = Option::<AffinePoint>::from(AffinePoint::from_sec1_point(&q))?;
            let d = Option::<Scalar>::from(Scalar::from_repr(random[..32].try_into().ok()?))?;
            if bool::from(d.is_zero()) {
                return None;
            }
            let e = (ProjectivePoint::GENERATOR * d).to_affine().to_sec1_point(false);
            let z = (ProjectivePoint::from(q) * d).to_affine().to_sec1_point(false);
            let (ex, ey, zx) = (e.x()?, e.y()?, z.x()?);
            let s = kdfe(zx, b"IDENTITY", ex, x, 256).try_into().ok()?;
            let point = [&[0, 32][..], ex, &[0, 32], ey].concat();
            Some((s, point))
        }
    }
}

/// MakeCredential of `credential` (1 to 32 bytes) to `ek` for the object
/// named `name` (the AK: TPM_ALG_SHA256 then SHA-256 of its TPMT_PUBLIC).
pub fn make_credential(
    ek: &EkPublic,
    name: &[u8],
    credential: &[u8],
    random: &[u8; 64],
) -> Option<Credential> {
    if credential.is_empty() || credential.len() > MAX_CREDENTIAL || name.len() != 34 {
        return None;
    }
    let (seed, secret) = seed(ek, random)?;
    let sym: [u8; 16] = kdfa(&seed, b"STORAGE", name, &[], 128).try_into().ok()?;
    let mut ident = [&(credential.len() as u16).to_be_bytes()[..], credential].concat();
    cfb_mode::Encryptor::<aes::Aes128>::new(&sym.into(), &[0u8; 16].into())
        .encrypt(ident.as_mut_slice());
    let mac_key = kdfa(&seed, b"INTEGRITY", &[], &[], 256);
    let mac = hmac(&mac_key, &[&ident, name]);
    let blob = [&[0, 32][..], &mac, &ident].concat();
    Some(Credential { blob, secret })
}
