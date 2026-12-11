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

//! OP_FOCUS_PASS: the process that holds keyboard focus, the one the person is
//! typing in, says the open it is about to ask the shell for (a Terminal
//! launch, a Files open-with) is that of the person. The grant of the shell for that open
//! is then held (OP_FOCUS_GRANT_PASSED), once, within GRANT_MS. No other
//! process can pass: a background app never holds focus.

use crate::protocol::{Request, E_NOENT, E_PERM};
use crate::server::respond;
use crate::state::Context;

use super::focus_asker::{asker, group_of};

pub fn handle(ctx: &mut Context, sender_pid: u32, req: &Request, tx: &mut [u8]) {
    let holder = ctx.focus.current().and_then(|f| group_of(f.owner_pid));
    let me = asker(sender_pid);
    let rc = match (holder, me.group, me.now_ms) {
        (Some(h), Some(g), Some(now)) if h == g => {
            ctx.grants.pass(g, now);
            0
        }
        (_, _, None) => E_NOENT,
        _ => E_PERM,
    };
    let _ = respond::status(sender_pid, req, rc, tx);
}
