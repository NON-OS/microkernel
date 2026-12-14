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
//! The Marketplace window asks the Terminal to start an app built and
//! An app published on another machine (ADR 0003, unit 6). The Terminal
//! holds its files and FileSystem; the kernel takes the enrol of its root
//! from the store alone. Three frames beside START and STARTED, little
//! endian, each with the head of wire.rs:
//!
//! - ENROL, Terminal to store: the publisher key the listing was checked
//!   under, then the 314-byte record ASK_ENROL reads: the measurement, the
//!   caps, the release number and the v5 trailer at slot 0.
//! - REFUSED, Terminal to store: a u32 length, then the sentence of the
//!   check that refused, at most `SENTENCE_MAX` bytes of UTF-8.
//! - START_RELEASE, store to Terminal: as START, once the root is enrolled.

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::record::RECORD_LEN;
use super::wire::{head, named, parse_named, u32_at, HEAD, OP_STARTED};

pub const OP_ENROL: u16 = 3;
pub const OP_REFUSED: u16 = 4;
pub const OP_START_RELEASE: u16 = 5;

/// The longest sentence a refusal carries.
pub const SENTENCE_MAX: usize = 240;

/// A checked release, ready for the enrol ask.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Enrol {
    pub publisher: [u8; 32],
    pub record: [u8; RECORD_LEN],
}

impl Enrol {
    pub fn measurement(&self) -> [u8; 32] {
        let mut m = [0u8; 32];
        m.copy_from_slice(&self.record[..32]);
        m
    }
}

/// What the Terminal answered a request with.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reply<'a> {
    Started(i32),
    Enrol(Box<Enrol>),
    Refused(&'a [u8]),
}

pub fn enrol(seq: u32, e: &Enrol) -> Vec<u8> {
    let mut out = head(seq, OP_ENROL);
    out.extend_from_slice(&e.publisher);
    out.extend_from_slice(&e.record);
    out
}

/// The refusal of request `seq`, its sentence cut to `SENTENCE_MAX` bytes
/// on a character boundary.
pub fn refused(seq: u32, sentence: &str) -> Vec<u8> {
    let cut = (0..=sentence.len().min(SENTENCE_MAX))
        .rev()
        .find(|&n| sentence.is_char_boundary(n))
        .unwrap_or(0);
    let mut out = head(seq, OP_REFUSED);
    out.extend_from_slice(&(cut as u32).to_le_bytes());
    out.extend_from_slice(&sentence.as_bytes()[..cut]);
    out
}

pub fn start_release(seq: u32, name: &[u8]) -> Option<Vec<u8>> {
    named(seq, OP_START_RELEASE, name)
}

pub fn parse_start_release(frame: &[u8]) -> Option<(u32, &[u8])> {
    parse_named(frame, OP_START_RELEASE)
}

/// The answer to request `seq`, or None for a frame cut short, padded, of
/// another request or of no op an answer has.
pub fn parse_reply(frame: &[u8], seq: u32) -> Option<Reply<'_>> {
    (u32_at(frame, 0)? == seq && frame.get(6..8)? == [0, 0]).then_some(())?;
    let body = &frame[HEAD..];
    match u16::from_le_bytes(frame.get(4..6)?.try_into().ok()?) {
        OP_STARTED => Some(Reply::Started(i32::from_le_bytes(body.try_into().ok()?))),
        OP_ENROL if body.len() == 32 + RECORD_LEN => {
            let publisher = body[..32].try_into().ok()?;
            let record = body[32..].try_into().ok()?;
            Some(Reply::Enrol(Box::new(Enrol { publisher, record })))
        }
        OP_REFUSED => {
            let len = u32_at(body, 0)? as usize;
            let text = body.get(4..).filter(|t| t.len() == len && len <= SENTENCE_MAX)?;
            core::str::from_utf8(text).ok().map(|_| Reply::Refused(text))
        }
        _ => None,
    }
}
