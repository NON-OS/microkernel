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

//! A reply, rebuilt, handed to the session waiting on it.

use alloc::vec::Vec;

use crate::state::{RX_DEPTH, TABLE};
use crate::trace;

/// Hand a reply to the session waiting on one.
///
/// A reply names no session: it came back on a block the client handed out, and the
/// session that handed it out is the one holding a destination.
pub(super) fn deliver(body: &[u8]) {
    let mut owned = Vec::with_capacity(body.len());
    owned.extend_from_slice(body);
    let backlog = TABLE.lock().with_sphinx_session(|session| {
        session.push(owned);
        session.backlog()
    });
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
