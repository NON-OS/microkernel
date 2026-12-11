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

//! The EK public area a registrar accepts: a TPM2B_PUBLIC whose TPMT_PUBLIC
//! is exactly the TCG EK Credential Profile 2.0 template L-1 (RSA 2048) or
//! L-2 (ECC NIST P-256), field for field up to `unique`, then the key. Any
//! other object is refused, so the credential is only ever made to a key
//! the TPM derived from its endorsement seed under that template.

/// TPM_ALG ids and the template fields (TPM 2.0 Part 2; EK profile 2.4).
const ALG_RSA: u16 = 0x0001;
const ALG_ECC: u16 = 0x0023;
const ALG_SHA256: u16 = 0x000b;
const ALG_AES: u16 = 0x0006;
const ALG_CFB: u16 = 0x0043;
const ALG_NULL: u16 = 0x0010;
const NIST_P256: u16 = 0x0003;
const EK_ATTRIBUTES: u32 = 0x0003_00b2;
/// PolicyA: PolicySecret(TPM_RH_ENDORSEMENT).
pub const POLICY_A: [u8; 32] = [
    0x83, 0x71, 0x97, 0x67, 0x44, 0x84, 0xb3, 0xf8, 0x1a, 0x90, 0xcc, 0x8d, 0x46, 0xa5, 0xd7, 0x24,
    0xfd, 0x52, 0xd7, 0x6e, 0x06, 0x52, 0x0b, 0x64, 0xf2, 0xa1, 0xda, 0x1b, 0x33, 0x14, 0x69, 0xaa,
];

/// An EK public key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EkPublic {
    /// The modulus; the exponent is 65537.
    Rsa([u8; 256]),
    /// The point, x then y.
    Ecc([u8; 32], [u8; 32]),
}

fn shape(rsa: bool) -> alloc::vec::Vec<u8> {
    let mut p = alloc::vec::Vec::with_capacity(64);
    let put = |p: &mut alloc::vec::Vec<u8>, v: u16| p.extend_from_slice(&v.to_be_bytes());
    put(&mut p, if rsa { ALG_RSA } else { ALG_ECC });
    put(&mut p, ALG_SHA256);
    p.extend_from_slice(&EK_ATTRIBUTES.to_be_bytes());
    put(&mut p, 32);
    p.extend_from_slice(&POLICY_A);
    for v in [ALG_AES, 128, ALG_CFB, ALG_NULL] {
        put(&mut p, v);
    }
    match rsa {
        true => {
            put(&mut p, 2048);
            p.extend_from_slice(&0u32.to_be_bytes());
        }
        false => [NIST_P256, ALG_NULL].into_iter().for_each(|v| put(&mut p, v)),
    }
    p
}

/// A TPM2B field of exactly `n` bytes at the front of `b`, and the rest.
fn sized(b: &[u8], n: usize) -> Option<(&[u8], &[u8])> {
    let (len, rest) = b.split_first_chunk::<2>()?;
    (usize::from(u16::from_be_bytes(*len)) == n && rest.len() >= n).then(|| rest.split_at(n))
}

impl EkPublic {
    /// The key in `area`, a TPM2B_PUBLIC as the TPM marshals it, size first.
    pub fn parse(area: &[u8]) -> Option<EkPublic> {
        let (len, tpmt) = area.split_first_chunk::<2>()?;
        if usize::from(u16::from_be_bytes(*len)) != tpmt.len() {
            return None;
        }
        if let Some(rest) = tpmt.strip_prefix(shape(true).as_slice()) {
            let (n, end) = sized(rest, 256)?;
            return end.is_empty().then_some(EkPublic::Rsa(n.try_into().ok()?));
        }
        let rest = tpmt.strip_prefix(shape(false).as_slice())?;
        let (x, rest) = sized(rest, 32)?;
        let (y, end) = sized(rest, 32)?;
        end.is_empty().then_some(EkPublic::Ecc(x.try_into().ok()?, y.try_into().ok()?))
    }
}
