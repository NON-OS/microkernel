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

//! Whether an index the loader finds is its own (NKA-2026-006). Before NØNOS
//! holds the owner authorisation anyone can define 0x01000022 or 0x01000023
//! first, so the loader reads each index's public area with NV_ReadPublic
//! and compares it with its own definition, the state bits the TPM sets as
//! the index is used (WRITTEN, and WRITELOCKED on the base) masked. The name
//! the TPM answers must also be the hash of the public area it answers.
//! Equal public areas mean equal names, so this is the spec's name check.
//! An index of the right name with WRITTEN clear is adopted: it holds
//! nothing, and only the loader-bound policy can write it. Pure.

use super::pair::STATE_BITS;
use super::policy_cmd::{nv_read_public, parse_nv_public};
use super::policy_digest::name_of;
use super::submit::{send, Submit};
use super::wire::response_code;

/// What a TPM holds at an index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// No index there.
    Absent,
    /// The loader's own definition; `written` once the policy wrote it.
    Ours { written: bool },
    /// Another definition, or an answer that does not hold together: the
    /// floor cannot be read from it.
    Foreign,
    /// Another definition, made by the firmware: the platform hierarchy, which
    /// no running system holds, and a TPM clear leaves it.
    Firmware,
    /// The TPM did not say.
    Silent,
}

/// TPM_RC_HANDLE, format one, for any handle position.
fn no_such_index(rc: u32) -> bool {
    rc & 0x80 != 0 && rc & 0x3F == 0x0B
}

/// What `index` holds, against `expected`, the public area the loader
/// defines it with.
pub fn found(submit: &mut impl Submit, index: u32, expected: &[u8]) -> Found {
    let Some((r, n)) = send(submit, &nv_read_public(index)) else {
        return Found::Silent;
    };
    let Some(rc) = response_code(&r[..n]) else {
        return Found::Silent;
    };
    if rc != 0 {
        return if no_such_index(rc) { Found::Absent } else { Found::Silent };
    }
    let Some((public, name)) = parse_nv_public(&r, n) else {
        return Found::Foreign;
    };
    classify(&public, &name, expected)
}

/// `public` and `name` as a TPM answered them, against `expected`.
pub fn classify(public: &[u8], name: &[u8], expected: &[u8]) -> Found {
    if name != name_of(public) || public.len() < 10 {
        return Found::Foreign;
    }
    let attrs = u32::from_be_bytes([public[6], public[7], public[8], public[9]]);
    let mut masked = public.to_vec();
    masked[6..10].copy_from_slice(&(attrs & !STATE_BITS).to_be_bytes());
    if masked != expected {
        let firmware = attrs & super::pair::PLATFORMCREATE != 0;
        return if firmware { Found::Firmware } else { Found::Foreign };
    }
    Found::Ours { written: attrs & super::pair::WRITTEN != 0 }
}
