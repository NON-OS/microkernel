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
//! Meeting other cities over Nym: a visit, and a message. A peer is named
//! by the SHA-256 of its Nym address, never by an account.

use alloc::vec::Vec;

use super::flag::decode_flag;
use crate::bytes::{Cursor, Put};
use crate::error::LogError;

/// A read-only visit: `inbound` when the peer looked at this city, else
/// this city looked at those of the peer. `city` is the id of the visited log and
/// `through_seq` the last of its records the visit saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerVisit {
    pub inbound: bool,
    pub peer: [u8; 32],
    pub city: [u8; 16],
    pub through_seq: u64,
}

/// A message to or from a peer. `digest` is the SHA-256 of the whole
/// message as carried; `text` is what a person reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message<'a> {
    pub inbound: bool,
    pub peer: [u8; 32],
    pub digest: [u8; 32],
    pub text: &'a str,
}

impl PeerVisit {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u8(self.inbound as u8).bytes(&self.peer).bytes(&self.city).u64(self.through_seq);
    }

    pub fn decode(c: &mut Cursor<'_>) -> Result<PeerVisit, LogError> {
        Ok(PeerVisit {
            inbound: decode_flag(c.u8()?)?,
            peer: c.array()?,
            city: c.array()?,
            through_seq: c.u64()?,
        })
    }
}

impl<'a> Message<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u8(self.inbound as u8).bytes(&self.peer).bytes(&self.digest).text(self.text);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<Message<'a>, LogError> {
        Ok(Message {
            inbound: decode_flag(c.u8()?)?,
            peer: c.array()?,
            digest: c.array()?,
            text: c.text()?,
        })
    }
}
