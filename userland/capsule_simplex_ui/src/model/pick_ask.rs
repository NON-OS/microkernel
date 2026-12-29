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

//! What the window asks of Files for one file (nonos_pick_wire), as that
//! wire frames it: open one for it or save one, how far the person has got,
//! and the file's bytes in order. A request is made here and its answer read
//! here; the pump carries both to Files and back.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_pick_wire::*;

/// One call on Files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickAsk {
    /// A file to open, of at most this many bytes.
    Open(u64),
    /// A file of this many bytes to save, under this plain name.
    Save(u64, String),
    State,
    Read(u64),
    Write(u64, Vec<u8>),
    End,
}

/// Files' answer to one call: its status and, when OK, its body; and the
/// pid of the Files that answered, so a Files started again is not taken
/// for the one the pick was made in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickAnswer {
    pub status: u8,
    pub body: Vec<u8>,
    pub pid: u32,
}

impl PickAsk {
    pub fn op(&self) -> u8 {
        match self {
            PickAsk::Open(_) => ASK_OPEN,
            PickAsk::Save(..) => ASK_SAVE,
            PickAsk::State => STATE,
            PickAsk::Read(_) => READ,
            PickAsk::Write(..) => WRITE,
            PickAsk::End => END,
        }
    }

    /// The request frame, or None for one the wire cannot carry.
    pub fn frame(&self) -> Option<Vec<u8>> {
        let body = match self {
            PickAsk::Open(max) => ask_open_body(*max),
            PickAsk::Save(total, name) => ask_save_body(*total, name)?,
            PickAsk::State | PickAsk::End => Vec::new(),
            PickAsk::Read(offset) => read_body(*offset, CHUNK_MAX as u32),
            PickAsk::Write(offset, chunk) => write_body(*offset, chunk)?,
        };
        pick_frame(self.op(), P_OK, &body)
    }
}

/// The answer `frame` gives to `asked`, from Files at `pid`; None when it
/// is not one.
pub fn pick_answer(asked: &PickAsk, frame: &[u8], pid: u32) -> Option<PickAnswer> {
    let f = pick_decode(frame)?;
    (f.op == asked.op()).then(|| PickAnswer { status: f.status, body: f.body.to_vec(), pid })
}
