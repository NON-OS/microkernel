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

//! The floor pair as the loader defines it (NKA-2026-006), so the kernel
//! checks the pair against the definition itself, on the answer of the TPM,
//! before it seals the owner (nonos-bootloader/src/security/tpm_nv/pair.rs
//! and policy_digest.rs hold the copy of the loader; tpm_enroll_proofs checks the
//! two agree). An index is the when the name the TPM answers of the loader is the
//! hash of the public area it answers, and that area, with the state bits the
//! TPM sets as the index is used masked, is the definition. Pure.

use alloc::vec::Vec;

use crate::crypto::hash::sha256;

pub(in crate::security::tpm) const COUNTER: u32 = 0x0100_0022;
pub(in crate::security::tpm) const BASE: u32 = 0x0100_0023;

const TPM_ALG_SHA256: u16 = 0x000B;
const TPM_CC_POLICY_AUTHORIZE: u32 = 0x0000_016A;
/// The ref the release signs floor approvals under.
const FLOOR_REF: &[u8] = b"NONOS-ROLLBACK-FLOOR-v1";

/// TPMA_NV: COUNTER | POLICYWRITE | AUTHREAD | NO_DA, and the base
/// ORDINARY | POLICYWRITE | AUTHREAD | WRITEDEFINE | NO_DA.
const COUNTER_ATTRIBUTES: u32 = 0x0204_0018;
const BASE_ATTRIBUTES: u32 = 0x0204_2008;
/// WRITTEN and WRITELOCKED, which change as the index is used.
const STATE_BITS: u32 = (1 << 29) | (1 << 11);
const DATA_SIZE: u16 = 8;

/// PolicyAuthorize by the key named `key_name` under FLOOR_REF, from an
/// empty policy.
fn auth_policy(key_name: &[u8; 34]) -> [u8; 32] {
    let mut first = Vec::with_capacity(32 + 4 + 34);
    first.extend_from_slice(&[0u8; 32]);
    first.extend_from_slice(&TPM_CC_POLICY_AUTHORIZE.to_be_bytes());
    first.extend_from_slice(key_name);
    let mut second = Vec::with_capacity(32 + FLOOR_REF.len());
    second.extend_from_slice(&sha256(&first));
    second.extend_from_slice(FLOOR_REF);
    sha256(&second)
}

/// The TPMS_NV_PUBLIC the loader defines `index` with, under the release key
/// named `key_name`; `None` for an index that is not that of the pair.
pub(in crate::security::tpm) fn definition(index: u32, key_name: &[u8; 34]) -> Option<Vec<u8>> {
    let attributes = match index {
        COUNTER => COUNTER_ATTRIBUTES,
        BASE => BASE_ATTRIBUTES,
        _ => return None,
    };
    let policy = auth_policy(key_name);
    let mut p = Vec::with_capacity(14 + 32);
    p.extend_from_slice(&index.to_be_bytes());
    p.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    p.extend_from_slice(&attributes.to_be_bytes());
    p.extend_from_slice(&(policy.len() as u16).to_be_bytes());
    p.extend_from_slice(&policy);
    p.extend_from_slice(&DATA_SIZE.to_be_bytes());
    Some(p)
}

/// Whether `public` and `name`, as a TPM answered them, are `expected`.
pub(in crate::security::tpm) fn is_ours(public: &[u8], name: &[u8], expected: &[u8]) -> bool {
    if public.len() != expected.len() || public.len() < 10 || name.len() != 34 {
        return false;
    }
    if name[..2] != TPM_ALG_SHA256.to_be_bytes() || name[2..] != sha256(public)[..] {
        return false;
    }
    let attrs = u32::from_be_bytes([public[6], public[7], public[8], public[9]]);
    let mut masked = public.to_vec();
    masked[6..10].copy_from_slice(&(attrs & !STATE_BITS).to_be_bytes());
    masked == expected
}
