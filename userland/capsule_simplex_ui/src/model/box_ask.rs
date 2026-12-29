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

//! What the window asks of the core's box, as the box wire frames it
//! (nonos_serve_wire::boxed): the room its files have and whether the
//! chats are kept. A
//! request is made here and its answer read here; the pump carries both.

use alloc::vec;
use alloc::vec::Vec;

use nonos_serve_wire::boxed::{box_decode, box_put, BOX_HEADER, B_OK, FILE_ROOM, KEEP};

/// One call on the box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoxAsk {
    /// `KEEP` with its `what`: state, keep or forget.
    Keep(u8),
    /// `FILE_ROOM`.
    Room,
}

/// The box's answer to one call: its status, and its body when it is OK.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoxAnswer {
    pub op: u8,
    pub status: u8,
    pub body: Vec<u8>,
}

impl BoxAnswer {
    pub fn ok(&self) -> bool {
        self.status == B_OK
    }
}

impl BoxAsk {
    pub fn op(&self) -> u8 {
        match self {
            BoxAsk::Keep(_) => KEEP,
            BoxAsk::Room => FILE_ROOM,
        }
    }

    /// The request frame, or None for one the wire cannot carry.
    pub fn frame(&self) -> Option<Vec<u8>> {
        let body: Vec<u8> = match self {
            BoxAsk::Keep(what) => vec![*what],
            BoxAsk::Room => Vec::new(),
        };
        let mut out = vec![0u8; BOX_HEADER + body.len()];
        let len = box_put(&mut out, self.op(), 0, &body)?;
        out.truncate(len);
        Some(out)
    }
}

/// The answer a reply frame gives to `asked`, or None when it is not one.
pub fn answer(asked: &BoxAsk, frame: &[u8]) -> Option<BoxAnswer> {
    let f = box_decode(frame).ok()?;
    (f.op == asked.op()).then(|| BoxAnswer { op: f.op, status: f.status, body: f.body.to_vec() })
}
