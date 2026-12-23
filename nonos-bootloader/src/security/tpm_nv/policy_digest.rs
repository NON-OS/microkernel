// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The digests of the floor's policy, computed as the TPM computes them
//! (TPM 2.0 Part 3, 23.1 and the PolicyUpdate of each command), so the
//! loader defines the pair with the right authPolicy without a trial session.
//! The approved policies themselves the loader reads from the TPM
//! (PolicyGetDigest); the release tool computes them to sign. Pure.

extern crate alloc;

use alloc::vec::Vec;
use sha2::{Digest, Sha256};

/// The ref every floor approval is signed under, so a signature the release
/// key made for another use, the device secret's, never authorizes a floor
/// write.
pub const FLOOR_REF: &[u8] = b"NONOS-ROLLBACK-FLOOR-v1";

pub const TPM_CC_POLICY_AUTHORIZE: u32 = 0x0000_016A;
pub const TPM_CC_POLICY_COMMAND_CODE: u32 = 0x0000_016C;
pub const TPM_CC_POLICY_PCR: u32 = 0x0000_017F;
pub const TPM_CC_NV_INCREMENT: u32 = 0x0000_0134;
pub const TPM_CC_NV_WRITE: u32 = 0x0000_0137;
pub const TPM_CC_NV_WRITE_LOCK: u32 = 0x0000_0138;

/// The PCR the approved policies bind: PCR 4, the boot manager the firmware
/// ran, which is this loader as the release enrolled it.
pub const POLICY_PCR: u8 = 4;
/// The TPML_PCR_SELECTION of PCR 4 in the SHA-256 bank.
pub const PCR_SELECTION: [u8; 10] = [0, 0, 0, 1, 0x00, 0x0B, 3, 1 << POLICY_PCR, 0, 0];

const TPM_ALG_ECC: u16 = 0x0023;
const TPM_ALG_ECDSA: u16 = 0x0018;
const TPM_ALG_SHA256: u16 = 0x000B;
const TPM_ALG_NULL: u16 = 0x0010;
const TPM_ECC_NIST_P256: u16 = 0x0003;
/// `sign` alone: the key verifies policy signatures and does nothing else.
const P256_ATTRIBUTES: u32 = 0x0004_0000;

pub(super) fn sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

/// The release policy key's TPMT_PUBLIC: a P-256 ECDSA verification key, the
/// same bytes the kernel's device secret loads (src/security/tpm/
/// device_secret/public.rs), so both name one key alike.
pub fn p256_public(x: &[u8; 32], y: &[u8; 32]) -> Vec<u8> {
    let mut p = Vec::with_capacity(96);
    p.extend_from_slice(&TPM_ALG_ECC.to_be_bytes());
    p.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    p.extend_from_slice(&P256_ATTRIBUTES.to_be_bytes());
    p.extend_from_slice(&0u16.to_be_bytes());
    p.extend_from_slice(&TPM_ALG_NULL.to_be_bytes());
    p.extend_from_slice(&TPM_ALG_ECDSA.to_be_bytes());
    p.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    p.extend_from_slice(&TPM_ECC_NIST_P256.to_be_bytes());
    p.extend_from_slice(&TPM_ALG_NULL.to_be_bytes());
    p.extend_from_slice(&32u16.to_be_bytes());
    p.extend_from_slice(x);
    p.extend_from_slice(&32u16.to_be_bytes());
    p.extend_from_slice(y);
    p
}

/// The name of an object or index whose public area is `public`:
/// `TPM_ALG_SHA256 || SHA-256(public)`.
pub fn name_of(public: &[u8]) -> [u8; 34] {
    let mut name = [0u8; 34];
    name[..2].copy_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    name[2..].copy_from_slice(&sha256(&[public]));
    name
}

/// The key's name: `TPM_ALG_SHA256 || SHA-256(TPMT_PUBLIC)`.
pub fn p256_name(x: &[u8; 32], y: &[u8; 32]) -> [u8; 34] {
    name_of(&p256_public(x, y))
}

/// The pair's authPolicy: PolicyAuthorize by the key named `key_name` under
/// FLOOR_REF, from an empty policy.
pub fn auth_policy(key_name: &[u8; 34]) -> [u8; 32] {
    let first = sha256(&[&[0u8; 32], &TPM_CC_POLICY_AUTHORIZE.to_be_bytes(), key_name]);
    sha256(&[&first, FLOOR_REF])
}

/// The policy the release approves for `cc` at `pcr4`: PolicyCommandCode,
/// then PolicyPCR over PCR 4 holding `pcr4`, from an empty policy; what a
/// policy session reaches and the approvals file names. The loader computes
/// it only to say whether this boot's PCR 4 has an approval at all.
pub fn approved(cc: u32, pcr4: &[u8; 32]) -> [u8; 32] {
    let coded = sha256(&[&[0u8; 32], &TPM_CC_POLICY_COMMAND_CODE.to_be_bytes(), &cc.to_be_bytes()]);
    let pcr_digest = sha256(&[pcr4]);
    sha256(&[&coded, &TPM_CC_POLICY_PCR.to_be_bytes(), &PCR_SELECTION, &pcr_digest])
}

/// `H(approvedPolicy || policyRef)`: what the release key signs and
/// VerifySignature checks (Part 3, 23.16).
pub fn a_hash(approved: &[u8; 32]) -> [u8; 32] {
    sha256(&[approved, FLOOR_REF])
}
