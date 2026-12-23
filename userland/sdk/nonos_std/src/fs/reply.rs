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

//! A vfs reply read only when it is one: vfs's magic and version, the op
//! asked, its status in and 0, its body what follows; a value read from
//! the body only when the body holds it.

use super::frame::{BODY_OFF, MAGIC, STATUS_OFF, VERSION};

/// Why a reply is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refused {
    /// Shorter than its header and status.
    Short,
    /// Another service's magic or version, or another op.
    Foreign,
    /// vfs refused the op.
    Rejected,
}

/// The body of `rx`, the whole reply to `op`.
pub(super) fn body(rx: &[u8], op: u16) -> Result<&[u8], Refused> {
    if rx.len() < BODY_OFF {
        return Err(Refused::Short);
    }
    let ours = rx[..4] == MAGIC.to_le_bytes()
        && rx[4..6] == VERSION.to_le_bytes()
        && rx[6..8] == op.to_le_bytes();
    if !ours {
        return Err(Refused::Foreign);
    }
    if rx[STATUS_OFF..BODY_OFF] != [0; 4] {
        return Err(Refused::Rejected);
    }
    Ok(&rx[BODY_OFF..])
}

/// The first word of a body, when it holds one.
pub(super) fn word(body: &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(body.get(..4)?.try_into().ok()?))
}

/// The bytes a write reply says were written: no more than were sent.
pub(super) fn wrote(body: &[u8], sent: usize) -> Option<usize> {
    word(body).map(|n| n as usize).filter(|&n| n <= sent)
}
