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

//! The protected floor pair (NKA-2026-006): a counter at 0x01000022 and a
//! base at 0x01000023, both defined under TPM_RH_OWNER. Each is written only
//! under its authPolicy, PolicyAuthorize by the release policy key, so an
//! increment or a base write succeeds only in a policy the release approved:
//! the command code and PCR 4 as the enrolled loader leaves it. Reads stay
//! authorized by the index with an empty password, as the kernel reads them.
//! An owner index cannot carry POLICY_DELETE (TPM_RC_ATTRIBUTES), so deletion
//! is closed by the owner and lockout authorisations instead.

extern crate alloc;

use alloc::vec::Vec;

use super::wire::{auth_area, frame, tpm2b, TPM_RS_PW, TPM_ST_SESSIONS};

pub const COUNTER: u32 = 0x0100_0022;
pub const BASE: u32 = 0x0100_0023;

/// A floor counter and the base beside it, both defined as the boot pair
/// is (the attributes and authPolicy below), and whether a new base carries
/// the floor of the old pair across.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    pub counter: u32,
    pub base: u32,
    pub carries_old: bool,
    /// The floor shadow says that a floor above 0 ran in it.
    pub kept: bool,
}

/// The rollback floor of the boot image.
pub const BOOT: Pair = Pair { counter: COUNTER, base: BASE, carries_old: true, kept: false };
/// The packages drive serial floor (H-55): the kernel keeps no drive of
/// that role whose signed serial is below it.
pub const DRIVE_PACKAGES: Pair =
    Pair { counter: 0x0100_0024, base: 0x0100_0025, carries_old: false, kept: false };
/// The models drive serial floor (H-55).
pub const DRIVE_MODELS: Pair =
    Pair { counter: 0x0100_0026, base: 0x0100_0027, carries_old: false, kept: false };

pub const TPM_RH_OWNER: u32 = 0x4000_0001;
pub const TPM_ALG_SHA256: u16 = 0x000B;
const TPM_CC_NV_DEFINE_SPACE: u32 = 0x0000_012A;

/// TPMA_NV bits (TPM 2.0 Part 2, 13.4).
pub const POLICYWRITE: u32 = 1 << 3;
pub const NT_COUNTER: u32 = 1 << 4;
pub const WRITELOCKED: u32 = 1 << 11;
pub const WRITEDEFINE: u32 = 1 << 13;
pub const AUTHREAD: u32 = 1 << 18;
pub const NO_DA: u32 = 1 << 25;
pub const WRITTEN: u32 = 1 << 29;
pub const PLATFORMCREATE: u32 = 1 << 30;

/// The counter: COUNTER | POLICYWRITE | AUTHREAD | NO_DA.
pub const COUNTER_ATTRIBUTES: u32 = NT_COUNTER | POLICYWRITE | AUTHREAD | NO_DA;
/// The base: ORDINARY | POLICYWRITE | AUTHREAD | WRITEDEFINE | NO_DA.
pub const BASE_ATTRIBUTES: u32 = POLICYWRITE | AUTHREAD | WRITEDEFINE | NO_DA;
/// The state bits the TPM sets as an index is used; they change the name and
/// are masked when an index found is compared with the definition of the loader.
pub const STATE_BITS: u32 = WRITTEN | WRITELOCKED;

pub const DATA_SIZE: u16 = 8;

/// The TPMS_NV_PUBLIC of `index` with `attributes` and `auth_policy`.
pub fn nv_public(index: u32, attributes: u32, auth_policy: &[u8; 32]) -> Vec<u8> {
    let mut p = Vec::with_capacity(14 + 32);
    p.extend_from_slice(&index.to_be_bytes());
    p.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    p.extend_from_slice(&attributes.to_be_bytes());
    tpm2b(&mut p, auth_policy);
    p.extend_from_slice(&DATA_SIZE.to_be_bytes());
    p
}

/// The public area of the boot counter as the loader defines it.
#[cfg(test)]
pub fn counter_public(auth_policy: &[u8; 32]) -> Vec<u8> {
    nv_public(COUNTER, COUNTER_ATTRIBUTES, auth_policy)
}

/// The public area of the boot base as the loader defines it.
#[cfg(test)]
pub fn base_public(auth_policy: &[u8; 32]) -> Vec<u8> {
    nv_public(BASE, BASE_ATTRIBUTES, auth_policy)
}

/// TPM2_NV_DefineSpace of `public` under the owner hierarchy, with the empty
/// owner password and an empty index authValue: with POLICYWRITE that value
/// opens no write, and with AUTHREAD it is what every reader presents.
pub fn define(public: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(32 + public.len());
    body.extend_from_slice(&TPM_RH_OWNER.to_be_bytes());
    auth_area(&mut body, TPM_RS_PW);
    // auth: TPM2B_AUTH, empty.
    body.extend_from_slice(&0u16.to_be_bytes());
    tpm2b(&mut body, public);
    frame(TPM_ST_SESSIONS, TPM_CC_NV_DEFINE_SPACE, &body)
}
