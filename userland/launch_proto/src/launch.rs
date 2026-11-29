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

//! OP_LAUNCH: one label opened, or brought forward, and the shell's words.

use crate::limits::WORDS_MAX;
use crate::read::{label_ok, printable, WireError};
use crate::status::Status;

/// A launch request's body: the label, checked.
pub fn read_launch_request(body: &[u8]) -> Result<&[u8], WireError> {
    if label_ok(body) {
        Ok(body)
    } else {
        Err(WireError::Label)
    }
}

/// The reply: `status`, then `words`, the shell's own.
pub fn write_launch_reply(
    out: &mut [u8],
    status: Status,
    words: &[u8],
) -> Result<usize, WireError> {
    if words.is_empty() || words.len() > WORDS_MAX || !printable(words) {
        return Err(WireError::Words);
    }
    let end = 2 + words.len();
    let room = out.get_mut(..end).ok_or(WireError::Room)?;
    room[0] = status as u8;
    room[1] = words.len() as u8;
    room[2..].copy_from_slice(words);
    Ok(end)
}

/// A launch reply's body read and checked whole.
pub fn read_launch_reply(reply: &[u8]) -> Result<(Status, &[u8]), WireError> {
    let head = reply.get(..2).ok_or(WireError::Short)?;
    let status = Status::from_byte(head[0])?;
    let len = head[1] as usize;
    let words = reply.get(2..2 + len).ok_or(WireError::Short)?;
    if reply.len() > 2 + len {
        return Err(WireError::Trailing);
    }
    if words.is_empty() || !printable(words) {
        return Err(WireError::Words);
    }
    Ok((status, words))
}
