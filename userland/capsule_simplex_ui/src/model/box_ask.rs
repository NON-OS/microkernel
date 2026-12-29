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
//! (nonos_serve_wire::boxed): the room its files have, a file put in or
//! read out a chunk at a time or dropped, and whether the chats are kept. A
//! request is made here and its answer read here; the pump carries both.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_serve_wire::boxed::{
    box_decode, box_put, drop_body, get_body, put_body, Put, BOX_HEADER, BOX_MAX_BODY, B_OK,
    FILE_DROP, FILE_GET, FILE_PUT, FILE_ROOM, KEEP,
};

/// One call on the box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoxAsk {
    /// `KEEP` with its `what`: state, keep or forget.
    Keep(u8),
    /// `FILE_ROOM`.
    Room,
    /// `FILE_PUT`: a chunk of a file of `total` bytes at `offset`.
    Put { offset: u64, total: u64, name: String, chunk: Vec<u8> },
    /// `FILE_GET`: up to `max` bytes of a file from `offset`.
    Get { offset: u64, max: u32, name: String },
    /// `FILE_DROP`.
    Drop(String),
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
            BoxAsk::Put { .. } => FILE_PUT,
            BoxAsk::Get { .. } => FILE_GET,
            BoxAsk::Drop(_) => FILE_DROP,
        }
    }

    /// The request frame, or None for one the wire cannot carry.
    pub fn frame(&self) -> Option<Vec<u8>> {
        let mut b = vec![0u8; BOX_MAX_BODY];
        let body: Vec<u8> = match self {
            BoxAsk::Keep(what) => vec![*what],
            BoxAsk::Room => Vec::new(),
            BoxAsk::Put { offset, total, name, chunk } => {
                let p = Put { offset: *offset, total: *total, name: name.as_bytes(), chunk };
                let n = put_body(&mut b, &p)?;
                b[..n].to_vec()
            }
            BoxAsk::Get { offset, max, name } => {
                let n = get_body(&mut b, *offset, *max, name.as_bytes())?;
                b[..n].to_vec()
            }
            BoxAsk::Drop(name) => {
                let n = drop_body(&mut b, name.as_bytes())?;
                b[..n].to_vec()
            }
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
