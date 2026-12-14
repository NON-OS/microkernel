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

//! The qualified name of a publish key, from its point alone (TPM 2.0
//! Part 1, names): the name is the name algorithm and SHA-256 of the
//! public area; the qualified name of a primary is the name algorithm and
//! SHA-256 of the handle of its hierarchy and that name. The public area
//! is the template of the publish key with the point the TPM made in its
//! unique field, so the name ties a signed structure to that template and
//! to the owner hierarchy. It does not show that a TPM holds the key.

use alloc::vec::Vec;

use nonos_hash::sha256;

use super::consts::{PUB_ATTRIBUTES, TPM_RH_OWNER};
use crate::consts::AK_LEN;

const TPM_ALG_ECC: u16 = 0x0023;
const TPM_ALG_SHA256: u16 = 0x000B;
const TPM_ALG_NULL: u16 = 0x0010;
const TPM_ALG_ECDSA: u16 = 0x0018;
const TPM_ECC_NIST_P256: u16 = 0x0003;

/// `TPMT_PUBLIC` of the publish key holding `point`, x then y.
pub fn public_area(point: &[u8; AK_LEN]) -> Vec<u8> {
    let mut out = Vec::with_capacity(90);
    for word in [TPM_ALG_ECC, TPM_ALG_SHA256] {
        out.extend_from_slice(&word.to_be_bytes());
    }
    out.extend_from_slice(&PUB_ATTRIBUTES.to_be_bytes());
    // authPolicy empty; no symmetric algorithm; ECDSA with SHA-256 on P-256; no KDF.
    for word in [0, TPM_ALG_NULL, TPM_ALG_ECDSA, TPM_ALG_SHA256, TPM_ECC_NIST_P256, TPM_ALG_NULL] {
        out.extend_from_slice(&word.to_be_bytes());
    }
    for half in point.chunks(AK_LEN / 2) {
        out.extend_from_slice(&(half.len() as u16).to_be_bytes());
        out.extend_from_slice(half);
    }
    out
}

/// The qualified name a quote by the publish key holding `point` carries
/// as its signer: 34 bytes.
pub fn qualified_name(point: &[u8; AK_LEN]) -> [u8; 34] {
    let mut name = TPM_ALG_SHA256.to_be_bytes().to_vec();
    name.extend_from_slice(&sha256(&public_area(point)));
    let mut under = TPM_RH_OWNER.to_be_bytes().to_vec();
    under.extend_from_slice(&name);
    let mut out = [0u8; 34];
    out[..2].copy_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    out[2..].copy_from_slice(&sha256(&under));
    out
}
