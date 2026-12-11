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

//! Opening a conversation, and what its state says: the stream it names,
//! whether it is sending, over or holding answered bytes.

use alloc::vec::Vec;

use super::super::frames::FIRST_SEQ;
use super::{Asked, Conv};

impl Conv {
    /// A conversation about to begin. Its first frame is the reset, and
    /// nothing goes before the proxy has answered it: a greeting that
    /// overtook it would be carried into whatever the proxy still held.
    pub fn opening(stream: u32) -> Conv {
        Conv {
            stream,
            seq: FIRST_SEQ,
            pending: Vec::new(),
            closed: false,
            broken: false,
            why: None,
            unsent: Vec::new(),
            asked: Some(Asked::Reset),
        }
    }

    /// The stream this conversation names.
    pub fn stream(&self) -> u32 {
        self.stream
    }

    /// Bytes are waiting to go, or have gone and are not answered yet.
    pub fn sending(&self) -> bool {
        !self.over() && (self.asked.is_some() || !self.unsent.is_empty())
    }

    /// Nothing more will be sent or received, apart from what is held.
    pub fn over(&self) -> bool {
        self.closed || self.broken
    }

    /// Everything the far end sent has been read and nothing more will come.
    pub fn ended(&self) -> bool {
        self.over() && self.pending.is_empty()
    }

    /// Bytes have arrived that the reader has not taken.
    pub fn holding(&self) -> bool {
        !self.pending.is_empty()
    }
}
