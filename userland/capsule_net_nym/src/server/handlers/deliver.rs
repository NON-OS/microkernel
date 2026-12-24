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

//! A message, rebuilt, handed to the session it is for, by serial.

use alloc::vec::Vec;

use crate::reply::MESSAGE_MAX;
use crate::state::{RX_DEPTH, TABLE};
use crate::trace;

/// Hand a message to the session with serial `owner`.
///
/// A reply names no session on the wire: it came back on a block the client
/// handed out, and the key of that block was kept with the serial of the
/// session it was built for. Mail nobody asked for goes to the session that
/// listens for it. A session that has closed since is gone, and so is what
/// was meant for it: dropped here, with no answer to anyone.
pub(super) fn deliver(owner: u64, body: &[u8]) {
    let mut owned = Vec::with_capacity(body.len());
    owned.extend_from_slice(body);
    let backlog = TABLE.lock().with_serial(owner, |session| {
        session.push(owned);
        session.backlog()
    });
    if backlog.is_none() {
        trace::say_num(
            b"push dropped: the session it was for has closed, bytes",
            body.len() as u64,
        );
    }
    // Half full means the reader has stopped collecting, and past full the
    // oldest message goes: worth a line before that happens, not after.
    if let Some((messages, bytes)) = backlog {
        if messages > RX_DEPTH / 2 {
            trace::say_two(
                b"reader falling behind: messages, bytes",
                messages as u64,
                bytes as u64,
            );
        }
    }
}

/// Whether the session with serial `owner` would take the largest message
/// mail rebuilds to (`MESSAGE_MAX`) with nothing it holds dropped for it; a
/// session that closed takes nothing.
pub(super) fn has_room(owner: u64) -> bool {
    TABLE.lock().with_serial(owner, |session| session.room_for(MESSAGE_MAX)).unwrap_or(false)
}
