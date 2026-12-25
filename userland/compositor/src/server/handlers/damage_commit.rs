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

use crate::protocol::{Request, E_INVAL};
use crate::server::respond;
use crate::state::commit_rule::{commit, Frame};
use crate::state::damage::Rect;
use crate::state::Context;

pub fn handle(
    ctx: &mut Context,
    sender_pid: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
) -> Result<(), &'static str> {
    // Only an empty rectangle or one off the canvas is refused; one past
    // an edge is cut to it (requests/area.rs).
    let area = crate::requests::area::damage_commit(body);
    let Some(a) = area.and_then(|a| a.clip(ctx.width, ctx.height)) else {
        return respond::status(sender_pid, req, E_INVAL, tx);
    };
    let r = Rect { x: a.x, y: a.y, width: a.width, height: a.height };
    let canvas = (ctx.width, ctx.height);
    let Context { scene, damage, flood, .. } = ctx;
    let f = Frame { scene, damage, flood, canvas };
    // Whatever was taken, the commit is answered 0 (state/commit_rule.rs).
    let _ = commit(f, sender_pid, r, nonos_libc::mk_uptime_ms());
    respond::status(sender_pid, req, 0, tx)
}
