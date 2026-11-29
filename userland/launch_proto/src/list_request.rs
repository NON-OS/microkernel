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

//! OP_LAUNCH_LIST's request, and its generations.

use crate::read::{u32_at, WireError};

/// The count that says the asker's list is the shell's still.
pub const UNCHANGED: u16 = 0xFFFF;

/// The generation after `g`: never 0, so 0 can mean "none held".
pub fn next_generation(g: u32) -> u32 {
    g.wrapping_add(1).max(1)
}

/// A list request's body: None for an empty one, else the generation held.
pub fn read_list_request(body: &[u8]) -> Result<Option<u32>, WireError> {
    match body.len() {
        0 => Ok(None),
        4 => match u32_at(body, 0)? {
            0 => Err(WireError::Generation),
            g => Ok(Some(g)),
        },
        n if n < 4 => Err(WireError::Short),
        _ => Err(WireError::Trailing),
    }
}

/// The reply for an asker whose `generation` is the shell's: no entries.
pub fn write_unchanged(out: &mut [u8], generation: u32) -> Result<usize, WireError> {
    if generation == 0 {
        return Err(WireError::Generation);
    }
    let room = out.get_mut(..6).ok_or(WireError::Room)?;
    room[..4].copy_from_slice(&generation.to_le_bytes());
    room[4..6].copy_from_slice(&UNCHANGED.to_le_bytes());
    Ok(6)
}
