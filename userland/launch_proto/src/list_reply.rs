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

//! OP_LAUNCH_LIST's reply, read and checked whole.

use crate::entries::{entry_at, Entries};
use crate::limits::ENTRIES_MAX;
use crate::list_request::UNCHANGED;
use crate::read::{u16_at, u32_at, WireError};

/// A list reply read: its generation, and its entries unless unchanged.
#[derive(Clone, Copy, Debug)]
pub struct ListReply<'a> {
    pub generation: u32,
    /// None when the asker's list is the shell's still.
    body: Option<(u16, &'a [u8])>,
}

impl<'a> ListReply<'a> {
    pub fn unchanged(&self) -> bool {
        self.body.is_none()
    }

    /// The entries, every one already checked; none when unchanged.
    pub fn entries(&self) -> Entries<'a> {
        match self.body {
            Some((count, rest)) => Entries { rest, left: count },
            None => Entries { rest: &[], left: 0 },
        }
    }
}

/// A list reply's body read and checked whole. `asked_with` is the
/// generation the request carried, if any: only then may the reply say
/// `UNCHANGED`, and only for that generation.
pub fn read_list_reply(reply: &[u8], asked_with: Option<u32>) -> Result<ListReply<'_>, WireError> {
    let generation = u32_at(reply, 0)?;
    if generation == 0 {
        return Err(WireError::Generation);
    }
    let count = u16_at(reply, 4)?;
    let mut rest = &reply[6..];
    if count == UNCHANGED {
        return match (asked_with == Some(generation), rest.is_empty()) {
            (false, _) => Err(WireError::Count),
            (true, false) => Err(WireError::Trailing),
            (true, true) => Ok(ListReply { generation, body: None }),
        };
    }
    if count as usize > ENTRIES_MAX {
        return Err(WireError::Count);
    }
    let body = rest;
    for _ in 0..count {
        rest = entry_at(rest)?.1;
    }
    if !rest.is_empty() {
        return Err(WireError::Trailing);
    }
    Ok(ListReply { generation, body: Some((count, body)) })
}
