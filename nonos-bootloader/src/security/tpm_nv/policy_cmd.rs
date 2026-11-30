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

//! The session, policy and key commands a floor write is authorized with,
//! built and parsed. Every read of an answer is bounded; nothing here panics
//! on what a part returns. Pure.

extern crate alloc;

use alloc::vec::Vec;

use super::pair::{TPM_ALG_SHA256, TPM_RH_OWNER};
use super::policy_digest::{PCR_SELECTION, TPM_CC_POLICY_AUTHORIZE, TPM_CC_POLICY_COMMAND_CODE, TPM_CC_POLICY_PCR};
use super::wire::{checked, frame, tpm2b, u16_at, u32_at, TPM_ST_NO_SESSIONS};

const TPM_CC_START_AUTH_SESSION: u32 = 0x0000_0176;
const TPM_CC_FLUSH_CONTEXT: u32 = 0x0000_0165;
const TPM_CC_POLICY_GET_DIGEST: u32 = 0x0000_0189;
const TPM_CC_LOAD_EXTERNAL: u32 = 0x0000_0167;
const TPM_CC_VERIFY_SIGNATURE: u32 = 0x0000_0177;
const TPM_CC_NV_READ_PUBLIC: u32 = 0x0000_0169;
const TPM_RH_NULL: u32 = 0x4000_0007;
const TPM_SE_POLICY: u8 = 0x01;
const TPM_ALG_NULL: u16 = 0x0010;
const TPM_ALG_ECDSA: u16 = 0x0018;
const TPM_ST_VERIFIED: u16 = 0x8022;

/// The nonce a session starts with. With no HMAC in these sessions it is
/// folded into nothing; the TPM requires one of at least 16 bytes.
pub const NONCE: [u8; 16] = *b"NONOS-FLOOR-SESS";

/// An unsalted, unbound policy session over SHA-256.
pub fn start_session() -> Vec<u8> {
    let mut body = Vec::with_capacity(40);
    body.extend_from_slice(&TPM_RH_NULL.to_be_bytes());
    body.extend_from_slice(&TPM_RH_NULL.to_be_bytes());
    tpm2b(&mut body, &NONCE);
    body.extend_from_slice(&0u16.to_be_bytes());
    body.push(TPM_SE_POLICY);
    body.extend_from_slice(&TPM_ALG_NULL.to_be_bytes());
    body.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    frame(TPM_ST_NO_SESSIONS, TPM_CC_START_AUTH_SESSION, &body)
}

/// The session's handle.
pub fn parse_session(resp: &[u8], n: usize) -> Option<u32> {
    u32_at(checked(resp, n)?, 10)
}

pub fn flush(handle: u32) -> Vec<u8> {
    frame(TPM_ST_NO_SESSIONS, TPM_CC_FLUSH_CONTEXT, &handle.to_be_bytes())
}

pub fn policy_command_code(session: u32, cc: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&session.to_be_bytes());
    body.extend_from_slice(&cc.to_be_bytes());
    frame(TPM_ST_NO_SESSIONS, TPM_CC_POLICY_COMMAND_CODE, &body)
}

/// PolicyPCR over PCR 4 as it is: an empty pcrDigest makes the TPM take the
/// PCR's present value, which PolicyGetDigest then reports.
pub fn policy_pcr(session: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(16);
    body.extend_from_slice(&session.to_be_bytes());
    body.extend_from_slice(&0u16.to_be_bytes());
    body.extend_from_slice(&PCR_SELECTION);
    frame(TPM_ST_NO_SESSIONS, TPM_CC_POLICY_PCR, &body)
}

pub fn get_digest(session: u32) -> Vec<u8> {
    frame(TPM_ST_NO_SESSIONS, TPM_CC_POLICY_GET_DIGEST, &session.to_be_bytes())
}

/// The policy digest a session holds.
pub fn parse_digest(resp: &[u8], n: usize) -> Option<[u8; 32]> {
    let r = checked(resp, n)?;
    if u16_at(r, 10)? != 32 {
        return None;
    }
    r.get(12..44)?.try_into().ok()
}

/// The release key's public half, loaded under the owner hierarchy: a key
/// loaded under the null hierarchy yields a null ticket, which
/// PolicyAuthorize refuses.
pub fn load_external(public: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(8 + public.len());
    body.extend_from_slice(&0u16.to_be_bytes());
    tpm2b(&mut body, public);
    body.extend_from_slice(&TPM_RH_OWNER.to_be_bytes());
    frame(TPM_ST_NO_SESSIONS, TPM_CC_LOAD_EXTERNAL, &body)
}

/// The loaded key's handle and the name the TPM gives it.
pub fn parse_loaded(resp: &[u8], n: usize) -> Option<(u32, Vec<u8>)> {
    let r = checked(resp, n)?;
    let handle = u32_at(r, 10)?;
    let len = u16_at(r, 14)? as usize;
    Some((handle, r.get(16..16 + len)?.to_vec()))
}

/// VerifySignature of the release's ECDSA signature (`r`, `s`) over `digest`.
pub fn verify_signature(key: u32, digest: &[u8; 32], r: &[u8; 32], s: &[u8; 32]) -> Vec<u8> {
    let mut body = Vec::with_capacity(112);
    body.extend_from_slice(&key.to_be_bytes());
    tpm2b(&mut body, digest);
    body.extend_from_slice(&TPM_ALG_ECDSA.to_be_bytes());
    body.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    tpm2b(&mut body, r);
    tpm2b(&mut body, s);
    frame(TPM_ST_NO_SESSIONS, TPM_CC_VERIFY_SIGNATURE, &body)
}

/// The TPMT_TK_VERIFIED ticket, whole, as PolicyAuthorize takes it back.
pub fn parse_ticket(resp: &[u8], n: usize) -> Option<Vec<u8>> {
    let r = checked(resp, n)?;
    if u16_at(r, 10)? != TPM_ST_VERIFIED {
        return None;
    }
    let end = 18 + u16_at(r, 16)? as usize;
    Some(r.get(10..end)?.to_vec())
}

pub fn policy_authorize(session: u32, approved: &[u8; 32], policy_ref: &[u8], key_name: &[u8], ticket: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + 6 + 32 + policy_ref.len() + key_name.len() + ticket.len());
    body.extend_from_slice(&session.to_be_bytes());
    tpm2b(&mut body, approved);
    tpm2b(&mut body, policy_ref);
    tpm2b(&mut body, key_name);
    body.extend_from_slice(ticket);
    frame(TPM_ST_NO_SESSIONS, TPM_CC_POLICY_AUTHORIZE, &body)
}

pub fn nv_read_public(index: u32) -> Vec<u8> {
    frame(TPM_ST_NO_SESSIONS, TPM_CC_NV_READ_PUBLIC, &index.to_be_bytes())
}

/// The index's TPMS_NV_PUBLIC and its name, as the TPM answers them.
pub fn parse_nv_public(resp: &[u8], n: usize) -> Option<(Vec<u8>, Vec<u8>)> {
    let r = checked(resp, n)?;
    let len = u16_at(r, 10)? as usize;
    let public = r.get(12..12 + len)?.to_vec();
    let name_len = u16_at(r, 12 + len)? as usize;
    let name = r.get(14 + len..14 + len + name_len)?.to_vec();
    Some((public, name))
}
