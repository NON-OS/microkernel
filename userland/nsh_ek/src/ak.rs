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

//! The TPM name of the attestation key a NØNOS kernel makes
//! (src/security/tpm/ak/template.rs): a restricted P-256 ECDSA signing key
//! over SHA-256, fixed to its TPM. The template is fixed, so the name
//! follows from the point alone, and a juror computes it from the akX and
//! akY the bond holds without asking the machine for anything.

use sha2::{Digest, Sha256};

/// The TPMT_PUBLIC up to `unique`: ECC, SHA-256 name, the attributes
/// 0x00050072, no policy, no symmetric, ECDSA with SHA-256, P-256, no KDF.
const SHAPE: [u8; 20] = [
    0x00, 0x23, 0x00, 0x0b, 0x00, 0x05, 0x00, 0x72, 0x00, 0x00, 0x00, 0x10, 0x00, 0x18, 0x00, 0x0b,
    0x00, 0x03, 0x00, 0x10,
];

/// TPM_ALG_SHA256, then SHA-256 of the TPMT_PUBLIC of the key at (x, y).
pub fn ak_name(x: &[u8; 32], y: &[u8; 32]) -> [u8; 34] {
    let mut h = Sha256::new();
    h.update(SHAPE);
    h.update([0x00, 0x20]);
    h.update(x);
    h.update([0x00, 0x20]);
    h.update(y);
    let mut name = [0u8; 34];
    name[..2].copy_from_slice(&[0x00, 0x0b]);
    name[2..].copy_from_slice(&h.finalize());
    name
}
