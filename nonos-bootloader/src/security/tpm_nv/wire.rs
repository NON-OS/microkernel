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

//! Framing for the commands the protected floor pair sends (TPM 2.0 Part 1,
//! 18.7 and 18.10): the header, the authorization areas, and a checked view
//! of an answer. Pure, so the host proofs mount it as it is.

extern crate alloc;

use alloc::vec::Vec;

pub const TPM_ST_NO_SESSIONS: u16 = 0x8001;
pub const TPM_ST_SESSIONS: u16 = 0x8002;
/// The password session: an authorization by a value, here always empty.
pub const TPM_RS_PW: u32 = 0x4000_0009;

/// A command: tag, total size, code, then `body`.
pub fn frame(tag: u16, cc: u32, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(10 + body.len());
    out.extend_from_slice(&tag.to_be_bytes());
    out.extend_from_slice(&((10 + body.len()) as u32).to_be_bytes());
    out.extend_from_slice(&cc.to_be_bytes());
    out.extend_from_slice(body);
    out
}

/// `bytes` as a TPM2B: a big-endian u16 size, then the bytes.
pub fn tpm2b(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
    out.extend_from_slice(bytes);
}

/// An authorization area of one session with an empty nonce, no attributes
/// set and an empty HMAC or password: the password session with the empty
/// password, or a policy session whose policy holds no PolicyAuthValue or
/// PolicyPassword. `continueSession` is clear, so the TPM flushes a policy
/// session once the command it authorizes has run.
pub fn auth_area(out: &mut Vec<u8>, session: u32) {
    out.extend_from_slice(&9u32.to_be_bytes());
    out.extend_from_slice(&session.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.push(0);
    out.extend_from_slice(&0u16.to_be_bytes());
}

/// The response code of an answer at least a header long.
pub fn response_code(resp: &[u8]) -> Option<u32> {
    let rc = resp.get(6..10)?;
    Some(u32::from_be_bytes([rc[0], rc[1], rc[2], rc[3]]))
}

/// The first `n` bytes of `resp` when they are a whole successful answer:
/// the size its header states, and response code 0.
pub fn checked(resp: &[u8], n: usize) -> Option<&[u8]> {
    let r = resp.get(..n)?;
    let size = r.get(2..6)?;
    let stated = u32::from_be_bytes([size[0], size[1], size[2], size[3]]) as usize;
    (stated == r.len() && response_code(r)? == 0).then_some(r)
}

/// The big-endian u32 at `at`.
pub fn u32_at(r: &[u8], at: usize) -> Option<u32> {
    let b = r.get(at..at + 4)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// The big-endian u16 at `at`.
pub fn u16_at(r: &[u8], at: usize) -> Option<u16> {
    let b = r.get(at..at + 2)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}
