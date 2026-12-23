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

//! The reply checks of the SDK's file client (sdk/nonos_std/src/fs/reply.rs,
//! with the frame it reads, as they ship): a vfs reply read only when it is
//! one, and a value read from its body only when the body holds it.

#[path = "../../../sdk/nonos_std/src/fs"]
pub mod fs {
    mod frame;
    mod reply;

    pub const BODY_OFF: usize = frame::BODY_OFF;
    pub const OPS: [u16; 8] = [
        frame::OP_OPEN,
        frame::OP_CLOSE,
        frame::OP_READ,
        frame::OP_WRITE,
        frame::OP_STAT,
        frame::OP_LIST,
        frame::OP_MKDIR,
        frame::OP_UNLINK,
    ];
    pub const OPEN_FLAGS: [u32; 2] = [frame::O_CREATE, frame::O_TRUNC];

    /// The reply's body, or why it is not taken: 1 short, 2 another
    /// service's or op's, 3 refused by vfs.
    pub fn body(rx: &[u8], op: u16) -> Result<&[u8], u8> {
        reply::body(rx, op).map_err(|r| match r {
            reply::Refused::Short => 1,
            reply::Refused::Foreign => 2,
            reply::Refused::Rejected => 3,
        })
    }

    /// The first word of a body, when it holds one.
    pub fn word(body: &[u8]) -> Option<u32> {
        reply::word(body)
    }

    /// The bytes a write reply says were written, no more than were sent.
    pub fn wrote(body: &[u8], sent: usize) -> Option<usize> {
        reply::wrote(body, sent)
    }

    /// A request frame of `op`, as the client writes one.
    pub fn frame(op: u16, body: &[u8]) -> alloc::vec::Vec<u8> {
        frame::frame(op, body)
    }
}

#[cfg(test)]
mod tests;
