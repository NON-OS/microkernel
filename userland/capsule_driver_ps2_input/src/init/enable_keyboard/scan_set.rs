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

//! Whether the controller translates the keyboard's codes, read from the
//! keyboard's ID. An MF2 keyboard answers F2 with AB 83 (AB 84 a short
//! laptop one); the controller translates 83 to 41 (84 to 54) when its
//! translation is on, so AB 83 or AB 84 reaching the driver says its codes
//! come in set 2. A keyboard that does not answer is read as translated,
//! as before the ID was asked.

use crate::constants::{KBD_GET_ID, MOUSE_ACK};
use crate::init::enable_scanning::{read_reply, send};
use crate::init::wait::{ACK_TIMEOUT_MS, REPLY_TIMEOUT_MS};

const ID_FIRST: u8 = 0xAB;

pub(super) fn untranslated(grant_id: u64) -> Result<bool, &'static str> {
    if send(grant_id, KBD_GET_ID, ACK_TIMEOUT_MS)? != Some(MOUSE_ACK) {
        return Ok(false);
    }
    let first = read_reply(grant_id, REPLY_TIMEOUT_MS)?;
    let second = read_reply(grant_id, REPLY_TIMEOUT_MS)?;
    Ok(first == Some(ID_FIRST) && matches!(second, Some(0x83 | 0x84)))
}
