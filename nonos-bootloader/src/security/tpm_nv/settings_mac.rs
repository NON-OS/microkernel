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

//! The seal on the saved kernel setup: TPM2_HMAC under a key the TPM derives
//! again each time and never gives out, the construction the kernel derives
//! its machine key with (src/security/tpm/machine_key). The key is a primary
//! of the owner hierarchy whose policy is PCR 7 and PCR 12 as they are now.
//!
//! PCR 7 is the Secure Boot policy, so settings sealed under another one do
//! not open. PCR 12 is still at its start here and the loader extends it with
//! the settings before the hand-off (setup/measure.rs), so once the kernel
//! runs nothing can derive this key until the machine restarts. PCR 4 and 9
//! are left out: a new release would otherwise lose the settings. Pure.

extern crate alloc;
use alloc::vec::Vec;

use super::pair::{TPM_ALG_SHA256, TPM_RH_OWNER};
use super::policy_cmd::{
    flush, get_digest, parse_digest, parse_session, policy_command_code, start_session,
};
use super::policy_digest::TPM_CC_POLICY_PCR;
use super::settings_lock::{lock_state, Lock};
use super::submit::{send, Submit};
use super::wire::{
    auth_area, checked, frame, tpm2b, u16_at, u32_at, TPM_RS_PW, TPM_ST_NO_SESSIONS,
    TPM_ST_SESSIONS,
};

const TPM_CC_CREATE_PRIMARY: u32 = 0x0000_0131;
const TPM_CC_HMAC: u32 = 0x0000_0155;
const TPM_ALG_HMAC: u16 = 0x0005;
const TPM_ALG_KEYEDHASH: u16 = 0x0008;
/// fixedTPM, fixedParent, sensitiveDataOrigin and sign, as the machine key
/// of the kernel has: userWithAuth is clear, so only the policy opens it.
const OBJECT_ATTRIBUTES: u32 = 0x0004_0032;

/// One PCR selection, SHA-256 bank: PCR 7 and PCR 12.
pub const SELECTION: [u8; 10] = [0, 0, 0, 1, 0x00, 0x0B, 3, 0x80, 0x10, 0x00];

/// The seal over `data`, or None when the TPM does not give one, or gives
/// one the running system could make too. Every session and object taken is given back on every path.
pub fn settings_mac(submit: &mut impl Submit, data: &[u8]) -> Option<[u8; 32]> {
    if lock_state(submit) != Lock::Open {
        return None;
    }
    let session = open(submit)?;
    let mac = under(submit, session, data);
    /* An HMAC that ran ended the session; flushing it again is refused. */
    let _ = send(submit, &flush(session));
    mac
}

fn open(submit: &mut impl Submit) -> Option<u32> {
    let (r, n) = send(submit, &start_session())?;
    parse_session(&r, n)
}

fn done(submit: &mut impl Submit, cmd: &[u8]) -> Option<()> {
    let (r, n) = send(submit, cmd)?;
    checked(&r, n).map(|_| ())
}

fn under(submit: &mut impl Submit, session: u32, data: &[u8]) -> Option<[u8; 32]> {
    done(submit, &policy_pcrs(session))?;
    let (r, n) = send(submit, &get_digest(session))?;
    let policy = parse_digest(&r, n)?;
    let key = create(submit, &policy)?;
    let mac = send(submit, &hmac(key, session, data)).and_then(|(r, n)| parse_hmac(&r, n));
    let _ = send(submit, &flush(key));
    mac
}

/// The primary, by the empty owner password, then, on a machine whose owner
/// NØNOS sealed, by the owner policy that allows CreatePrimary alone.
fn create(submit: &mut impl Submit, policy: &[u8; 32]) -> Option<u32> {
    let (r, n) = send(submit, &create_primary(policy, TPM_RS_PW))?;
    if let Some(ok) = checked(&r, n) {
        return u32_at(ok, 10);
    }
    let session = open(submit)?;
    let key = done(submit, &policy_command_code(session, TPM_CC_CREATE_PRIMARY)).and_then(|()| {
        let (r, n) = send(submit, &create_primary(policy, session))?;
        u32_at(checked(&r, n)?, 10)
    });
    if key.is_none() {
        let _ = send(submit, &flush(session));
    }
    key
}

/// PolicyPCR over the selection as the PCRs are now.
pub fn policy_pcrs(session: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(16);
    body.extend_from_slice(&session.to_be_bytes());
    body.extend_from_slice(&0u16.to_be_bytes());
    body.extend_from_slice(&SELECTION);
    frame(TPM_ST_NO_SESSIONS, TPM_CC_POLICY_PCR, &body)
}

pub fn create_primary(policy: &[u8; 32], auth: u32) -> Vec<u8> {
    let mut public = Vec::with_capacity(50);
    public.extend_from_slice(&TPM_ALG_KEYEDHASH.to_be_bytes());
    public.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    public.extend_from_slice(&OBJECT_ATTRIBUTES.to_be_bytes());
    tpm2b(&mut public, policy);
    public.extend_from_slice(&TPM_ALG_HMAC.to_be_bytes());
    public.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    public.extend_from_slice(&0u16.to_be_bytes());
    let mut body = Vec::with_capacity(80);
    body.extend_from_slice(&TPM_RH_OWNER.to_be_bytes());
    auth_area(&mut body, auth);
    /* inSensitive: no auth value and no data; the TPM makes the key. */
    tpm2b(&mut body, &[0, 0, 0, 0]);
    tpm2b(&mut body, &public);
    /* outsideInfo empty, creationPCR none. */
    body.extend_from_slice(&0u16.to_be_bytes());
    body.extend_from_slice(&0u32.to_be_bytes());
    frame(TPM_ST_SESSIONS, TPM_CC_CREATE_PRIMARY, &body)
}

pub fn hmac(key: u32, session: u32, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(24 + data.len());
    body.extend_from_slice(&key.to_be_bytes());
    auth_area(&mut body, session);
    tpm2b(&mut body, data);
    body.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    frame(TPM_ST_SESSIONS, TPM_CC_HMAC, &body)
}

/// With a session on the command, a parameter size precedes the digest.
fn parse_hmac(resp: &[u8], n: usize) -> Option<[u8; 32]> {
    let r = checked(resp, n)?;
    if u16_at(r, 14)? != 32 {
        return None;
    }
    r.get(16..48)?.try_into().ok()
}
