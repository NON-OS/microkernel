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

//! The attestation key public area a machine reports (TPM2_ReadPublic,
//! TPM 2.0 Part 3, 12.4), as a TPM2B_PUBLIC: accepted only in the exact
//! shape of the kernel AK template (`src/security/tpm/ak/template.rs`),
//! a restricted P-256 ECDSA signing key over SHA-256 fixed to its TPM, with
//! both coordinates 32 bytes and nothing trailing.

use crate::Error;

/// The template up to `unique`: ECC, SHA-256 name, the attributes
/// 0x00050072, no policy, no symmetric, ECDSA with SHA-256, P-256, no KDF.
const SHAPE: [u8; 18] = [
    0x00, 0x23, 0x00, 0x0b, 0x00, 0x05, 0x00, 0x72, 0x00, 0x00, 0x00, 0x10, 0x00, 0x18, 0x00, 0x0b,
    0x00, 0x03,
];
const KDF_NULL: [u8; 2] = [0x00, 0x10];

/// An attestation key: its TPM name and its point.
pub struct AkPublic {
    /// TPM_ALG_SHA256, then SHA-256 of the TPMT_PUBLIC.
    pub name: [u8; 34],
    /// x, then y.
    pub point: [u8; 64],
}

/// The AK in `area`, a TPM2B_PUBLIC; refused in any other shape.
pub fn ak_public(area: &[u8]) -> Result<AkPublic, Error> {
    let bad = Error::Value("AK public area: not the kernel AK template");
    let (size, tpmt) = area.split_at_checked(2).ok_or(bad.clone())?;
    if usize::from(u16::from_be_bytes([size[0], size[1]])) != tpmt.len() {
        return Err(bad);
    }
    let rest = tpmt.strip_prefix(&SHAPE[..]).and_then(|r| r.strip_prefix(&KDF_NULL[..]));
    let [0x00, 0x20, xy @ ..] = rest.ok_or(bad.clone())? else { return Err(bad) };
    let (x, rest) = xy.split_at_checked(32).ok_or(bad.clone())?;
    let [0x00, 0x20, y @ ..] = rest else { return Err(bad) };
    let y: &[u8; 32] = y.try_into().map_err(|_| bad.clone())?;
    let mut point = [0u8; 64];
    point[..32].copy_from_slice(x);
    point[32..].copy_from_slice(y);
    // The shape above is all of the area but the point, so the name a
    // juror computes from the point alone (nsh_ek::ak_name) is this one.
    let x: &[u8; 32] = x.try_into().map_err(|_| bad.clone())?;
    let name = nsh_ek::ak_name(x, y);
    debug_assert_eq!(name[2..], nonos_hash::sha256(tpmt));
    Ok(AkPublic { name, point })
}
