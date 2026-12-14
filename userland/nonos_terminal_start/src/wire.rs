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
//! Two frames. The request, store to Terminal service: a u32 sequence, the
//! op START, a u16 zero, a u32 name length, the name. The answer, Terminal
//! to store service: the same sequence, the op STARTED, a u16 zero, an i32
//! status. All little endian. A frame cut short or with bytes past its body
//! is no frame.

use alloc::vec::Vec;

use super::name::{valid, NAME_MAX};

pub const OP_START: u16 = 1;
pub const OP_STARTED: u16 = 2;
pub(crate) const HEAD: usize = 8;

/// What the Terminal answers the store. A frame from any other sender is
/// dropped unanswered. It answers once the run is handed to a tab; a
/// refusal the kernel gives at the start shows on that tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Status {
    Started = 0,
    /// No app of that name is built and tagged here.
    NotInstalled = -2,
    /// Every tab is busy and no new one can open.
    Busy = -16,
    /// The frame or the name is malformed.
    Invalid = -22,
}

pub(crate) fn head(seq: u32, op: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEAD + 4 + NAME_MAX);
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

pub(crate) fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// The request for `name`, or None for a name no app can have.
pub fn request(seq: u32, name: &[u8]) -> Option<Vec<u8>> {
    named(seq, OP_START, name)
}

/// The sequence and the name of a request, or None.
pub fn parse_request(frame: &[u8]) -> Option<(u32, &[u8])> {
    parse_named(frame, OP_START)
}

/// A frame of op `op` that names one app.
pub(crate) fn named(seq: u32, op: u16, name: &[u8]) -> Option<Vec<u8>> {
    valid(name).then_some(())?;
    let mut out = head(seq, op);
    out.extend_from_slice(&(name.len() as u32).to_le_bytes());
    out.extend_from_slice(name);
    Some(out)
}

pub(crate) fn parse_named(frame: &[u8], want: u16) -> Option<(u32, &[u8])> {
    let seq = u32_at(frame, 0)?;
    let op = u16::from_le_bytes(frame.get(4..6)?.try_into().ok()?);
    let len = u32_at(frame, HEAD)? as usize;
    let name = frame.get(HEAD + 4..)?;
    let whole = op == want && frame[6..8] == [0, 0] && name.len() == len;
    (whole && valid(name)).then_some((seq, name))
}

pub fn answer(seq: u32, status: Status) -> Vec<u8> {
    let mut out = head(seq, OP_STARTED);
    out.extend_from_slice(&(status as i32).to_le_bytes());
    out
}

/// The status the Terminal answered request `seq` with, or None.
pub fn parse_answer(frame: &[u8], seq: u32) -> Option<i32> {
    let op = u16::from_le_bytes(frame.get(4..6)?.try_into().ok()?);
    let fits = frame.len() == HEAD + 4 && op == OP_STARTED && u32_at(frame, 0)? == seq;
    fits.then(|| i32::from_le_bytes(frame[HEAD..].try_into().unwrap_or([0xff; 4])))
}
