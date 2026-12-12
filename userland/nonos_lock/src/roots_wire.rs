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

//! The kept release roots between the shell and the keyring, framed as the
//! lock operations are (`wire.rs`): the keyring header and a body, a reply
//! of `seq u32 | status i32` and a body. The shell keeps the bytes on disk
//! beside the lock record; the keyring hands them to the kernel and asks it
//! for newer ones. Neither reads them: the kernel seal is the only check.
//!
//! | op | body | answer |
//! |---|---|---|
//! | `OP_ROOTS_LOAD` 36 | `pid u32 | kind u8 | bytes` | 0 + `restored u32`; `E_ACCES` the kernel refused the bytes; `E_EXIST` this boot is settled; `E_IO` the kernel could not derive its seal key; `E_INVAL` |
//! | `OP_ROOTS_STATE` 37 | `pid u32 | written u64` | 0 + `generation u64 | bytes`, the bytes empty when none is newer than `written` |
//!
//! `kind` is `KIND_NONE` with no bytes when there is no file, `KIND_FILE`
//! with the file as read, at most `ROOTS_MAX` bytes. Only the shell asks.

use alloc::vec::Vec;

use crate::wire::HDR_LEN;

pub const OP_ROOTS_LOAD: u16 = 36;
pub const OP_ROOTS_STATE: u16 = 37;
pub const OPS: [u16; 2] = [OP_ROOTS_LOAD, OP_ROOTS_STATE];

/// The kernel could not derive its seal key (op 14 `EIO`): nothing is
/// restored and enrolment of release apps is shut this boot.
pub const E_IO: i32 = -5;

pub const KIND_NONE: u8 = 0;
pub const KIND_FILE: u8 = 1;

/// The most bytes a hand-over carries: room past a sealed list, so a file
/// of any length up to this goes to the kernel as read and is judged there.
pub const ROOTS_MAX: usize = 2048;

/// What the shell hands over at start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handed<'a> {
    NoFile,
    File(&'a [u8]),
}

fn header(seq: u32, op: u16, body_len: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(HDR_LEN + body_len);
    v.extend_from_slice(&seq.to_le_bytes());
    v.extend_from_slice(&op.to_le_bytes());
    v.extend_from_slice(&0u16.to_le_bytes());
    v
}

/// `OP_ROOTS_LOAD`, or None for a file past `ROOTS_MAX`.
pub fn load_request(seq: u32, pid: u32, handed: Handed<'_>) -> Option<Vec<u8>> {
    let (kind, bytes) = match handed {
        Handed::NoFile => (KIND_NONE, &[][..]),
        Handed::File(b) if b.len() <= ROOTS_MAX => (KIND_FILE, b),
        Handed::File(_) => return None,
    };
    let mut v = header(seq, OP_ROOTS_LOAD, 5 + bytes.len());
    v.extend_from_slice(&pid.to_le_bytes());
    v.push(kind);
    v.extend_from_slice(bytes);
    Some(v)
}

pub fn state_request(seq: u32, pid: u32, written: u64) -> Vec<u8> {
    let mut v = header(seq, OP_ROOTS_STATE, 12);
    v.extend_from_slice(&pid.to_le_bytes());
    v.extend_from_slice(&written.to_le_bytes());
    v
}

/// The body of `OP_ROOTS_LOAD`: pid and what was handed over.
pub fn parse_load(body: &[u8]) -> Option<(u32, Handed<'_>)> {
    let pid = u32::from_le_bytes(body.get(..4)?.try_into().ok()?);
    let bytes = body.get(5..)?;
    match *body.get(4)? {
        KIND_NONE if bytes.is_empty() => Some((pid, Handed::NoFile)),
        KIND_FILE if bytes.len() <= ROOTS_MAX => Some((pid, Handed::File(bytes))),
        _ => None,
    }
}

/// The body of `OP_ROOTS_STATE`: pid and the generation the shell last wrote.
pub fn parse_state(body: &[u8]) -> Option<(u32, u64)> {
    if body.len() != 12 {
        return None;
    }
    let pid = u32::from_le_bytes(body[..4].try_into().ok()?);
    Some((pid, u64::from_le_bytes(body[4..].try_into().ok()?)))
}

/// The answer to `OP_ROOTS_STATE`: the generation, then the bytes to write.
pub fn state_answer(generation: u64, bytes: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(8 + bytes.len());
    v.extend_from_slice(&generation.to_le_bytes());
    v.extend_from_slice(bytes);
    v
}

/// A state answer read back: the generation and the bytes, None when short.
pub fn parse_state_answer(body: &[u8]) -> Option<(u64, &[u8])> {
    Some((u64::from_le_bytes(body.get(..8)?.try_into().ok()?), &body[8..]))
}
