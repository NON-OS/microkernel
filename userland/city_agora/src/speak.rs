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
//! What a city says first: a greeting to every peer it knows, and a
//! message to one of them with the record of having sent it.

use alloc::string::String;
use alloc::vec::Vec;

use crate::address::Address;
use crate::agora::{Agora, Note, Send};
use crate::frame::{Body, Frame, FrameError, TEXT_MAX};

impl Agora {
    /// A greeting to every peer: this city log and its length.
    pub fn hello(&mut self, log_id: [u8; 16], records: u64) -> Vec<Send> {
        let Some(me) = self.me else { return Vec::new() };
        // Cut to the limit at the edge of a character, so the name stays text.
        let mut end = self.name.len().min(crate::frame::NAME_MAX);
        while !self.name.is_char_boundary(end) {
            end -= 1;
        }
        let name = String::from(&self.name[..end]);
        let peers: Vec<Address> = self.peers.iter().map(|p| p.address).collect();
        let mut out = Vec::new();
        for to in peers {
            let body = Body::Hello { from: me, log_id, records, name: name.clone() };
            out.push((to, Frame { request: self.request(), body }));
        }
        out
    }

    /// A message to `peer`, and the record of having sent it.
    pub fn say(&mut self, peer: Address, text: &str) -> Result<(Send, Note), FrameError> {
        let me = self.me.ok_or(FrameError::Short)?;
        if text.len() > TEXT_MAX {
            return Err(FrameError::TooLong);
        }
        let frame = Frame {
            request: self.request(),
            body: Body::Message { from: me, text: String::from(text) },
        };
        let digest = nonos_hash::sha256(&frame.encode()?);
        let note =
            Note::Message { inbound: false, peer: peer.peer(), digest, text: String::from(text) };
        Ok(((peer, frame), note))
    }
}
