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

//! OP_FOCUS_HAND: the process that holds keyboard focus, the one the person is
//! typing in, sends the keys on to another running process it names by pid,
//! whose top window is focused and raised here as a press would: a program
//! sending the person to Files to pick a file. No other process can hand: a
//! background app never holds focus, and the keys go only once, as a grant.

use crate::protocol::{Request, E_INVAL, E_PERM};
use crate::server::respond;
use crate::state::Context;

use super::focus_asker::{asker, group_of};
use super::focus_grant::{bring_forward, target_of};

pub fn handle(ctx: &mut Context, sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if body.len() != 4 || body == [0; 4] {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    }
    let holder = ctx.focus.current().and_then(|f| group_of(f.owner_pid));
    let by = asker(sender_pid).group;
    let rc = match target_of(body) {
        Ok((target, now)) if ctx.grants.hand(target, now, by, holder) => {
            bring_forward(ctx, target);
            0
        }
        Ok(_) => E_PERM,
        Err(e) => e,
    };
    let _ = respond::status(sender_pid, req, rc, tx);
}
