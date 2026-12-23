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

//! The mark that settings were saved on this machine once: an NV index of the
//! loader, one byte, written at the first save and never cleared. A record
//! that is gone while the mark stands was deleted. Anyone who can clear the
//! TPM, or holds its owner authorization, can take the mark away; a running
//! system cannot delete the record itself.
//!
//! It is defined on a boot before any save, since the owner of the TPM may
//! be sealed later (NKA-2026-006), and then only its byte is written. Pure.

extern crate alloc;
use alloc::vec::Vec;

use super::submit::{send, Submit};
use super::wire::{
    auth_area, checked, frame, response_code, tpm2b, u16_at, u32_at, TPM_RS_PW, TPM_ST_NO_SESSIONS,
    TPM_ST_SESSIONS,
};

const TPM_CC_NV_DEFINE_SPACE: u32 = 0x0000_012A;
const TPM_CC_NV_WRITE: u32 = 0x0000_0137;
const TPM_CC_NV_READ_PUBLIC: u32 = 0x0000_0169;
const TPM_RH_OWNER: u32 = 0x4000_0001;
const TPM_ALG_SHA256: u16 = 0x000B;
/// Beside the counter of the saves (consts.rs).
pub const MARK: u32 = 0x0100_0011;
/// AUTHWRITE, AUTHREAD and NO_DA, as the counter has them.
const ATTRIBUTES: u32 = 1 << 2 | 1 << 18 | 1 << 25;
/// Set by the TPM at the first write.
const WRITTEN: u32 = 1 << 29;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Nothing is defined there.
    Absent,
    /// Defined, and nothing was saved yet.
    Ready,
    Set,
    /// No answer, or an index of someone else.
    Unknown,
}

pub fn mark_state(submit: &mut impl Submit) -> Mark {
    let ask = frame(TPM_ST_NO_SESSIONS, TPM_CC_NV_READ_PUBLIC, &MARK.to_be_bytes());
    let Some((r, n)) = send(submit, &ask) else { return Mark::Unknown };
    match response_code(&r[..n]) {
        Some(0) => {}
        /* TPM_RC_HANDLE in format one, at any position. */
        Some(rc) if rc & 0x80 != 0 && rc & 0x3F == 0x0B => return Mark::Absent,
        _ => return Mark::Unknown,
    }
    let Some(r) = checked(&r, n) else { return Mark::Unknown };
    let ours = u32_at(r, 12) == Some(MARK) && u16_at(r, 16) == Some(TPM_ALG_SHA256);
    match u32_at(r, 18) {
        Some(ATTRIBUTES) if ours => Mark::Ready,
        Some(a) if ours && a == ATTRIBUTES | WRITTEN => Mark::Set,
        _ => Mark::Unknown,
    }
}

fn define() -> Vec<u8> {
    let mut public = Vec::with_capacity(14);
    public.extend_from_slice(&MARK.to_be_bytes());
    public.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    public.extend_from_slice(&ATTRIBUTES.to_be_bytes());
    tpm2b(&mut public, &[]);
    public.extend_from_slice(&1u16.to_be_bytes());
    let mut body = Vec::with_capacity(4 + 13 + 2 + 16);
    body.extend_from_slice(&TPM_RH_OWNER.to_be_bytes());
    auth_area(&mut body, TPM_RS_PW);
    tpm2b(&mut body, &[]);
    tpm2b(&mut body, &public);
    frame(TPM_ST_SESSIONS, TPM_CC_NV_DEFINE_SPACE, &body)
}

fn write() -> Vec<u8> {
    let mut body = Vec::with_capacity(8 + 13 + 3 + 2);
    body.extend_from_slice(&MARK.to_be_bytes());
    body.extend_from_slice(&MARK.to_be_bytes());
    auth_area(&mut body, TPM_RS_PW);
    tpm2b(&mut body, &[1]);
    body.extend_from_slice(&0u16.to_be_bytes());
    frame(TPM_ST_SESSIONS, TPM_CC_NV_WRITE, &body)
}

/// Define the mark where it is absent; how it stands after.
pub fn prepare(submit: &mut impl Submit) -> Mark {
    let state = mark_state(submit);
    if state != Mark::Absent {
        return state;
    }
    let _ = send(submit, &define());
    mark_state(submit)
}

/// Set the mark. Whether it stands after.
pub fn set(submit: &mut impl Submit) -> bool {
    if prepare(submit) != Mark::Ready {
        return mark_state(submit) == Mark::Set;
    }
    let _ = send(submit, &write());
    mark_state(submit) == Mark::Set
}
