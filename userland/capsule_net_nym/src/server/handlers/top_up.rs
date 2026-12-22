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

//! `answer_request` sends a recipient that asked the reply blocks it needs
//! past its reserve; `send_ahead` tops one up before it has to ask.

use nonos_libc::mk_uptime_ms;

use crate::reply::RECIPIENT_BYTES;
use crate::state::TABLE;

use super::top_up_send::{build, send};

/// Send more reply blocks to a recipient that has run low and asked.
///
/// A recipient keeps a reserve it will not spend, and once it is down to that
/// it stops answering and asks instead. Until it is topped up nothing further
/// arrives, which looks exactly like a transfer that stalled: the first part
/// of a page lands and the rest never does.
///
/// It names how many it wants. It is sent at least enough to leave it room
/// past its reserve and at most what one of its own requests may ask for;
/// forty, the old ceiling, was less than half of what a 100 KB answer
/// needs, so a large answer stalled at every reserve. The request came back
/// on a block of the session with serial `owner`, which sends the top up.
pub fn answer_request(tcp_port: u32, owner: u64, recipient: &[u8; RECIPIENT_BYTES], amount: u32) {
    let built = TABLE.lock().with_serial(owner, |session| {
        let count = session.surbs.asked(amount);
        let out = build(session, recipient, count)?;
        session.surbs.sent(count);
        Some((out, session.surbs.held()))
    });
    send(tcp_port, built, b"top up: blocks asked for, then held");
}

/// Send reply blocks before the far end has to ask.
///
/// Consulted as each answer arrives. Asking costs the far end a whole round
/// trip in which it sends nothing, every time it reaches its reserve; blocks
/// sent while it is still answering arrive before it gets there. The answer
/// came to the session with serial `owner`, so the blocks are built for it.
pub fn send_ahead(tcp_port: u32, owner: u64) {
    let now = mk_uptime_ms();
    let built = TABLE.lock().with_serial(owner, |session| {
        let count = session.surbs.top_up_due(now)?;
        let out = build(session, &session.recipient(), count)?;
        session.surbs.topped_up(count, now);
        Some((out, session.surbs.held()))
    });
    send(tcp_port, built, b"top up: blocks ahead of need, then held");
}
