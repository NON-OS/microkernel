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

//! NCMP 0x001F IDLE_BLANK: the word of the input router that no input came for
//! the policy screen timeout (1), or that input came again (0). Only
//! input_router may send it (E_PERM otherwise, looked up per request); any
//! other body is E_INVAL. Blank darkens every output as a closed lid does
//! (state/lid_rule.rs); waking draws the whole canvas again, unless the lid
//! still holds it dark.

use crate::protocol::{Request, E_INVAL, E_PERM};
use crate::server::respond;
use crate::server::router_pid::router_pid;
use crate::state::router_rule::admits;
use crate::state::Context;

pub fn handle(
    ctx: &mut Context,
    sender: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
) -> Result<(), &'static str> {
    if !admits(sender, router_pid()) {
        return respond::status(sender, req, E_PERM, tx);
    }
    let Some(blank) = crate::requests::toggles::idle_blank(body) else {
        return respond::status(sender, req, E_INVAL, tx);
    };
    ctx.dark_for.idle = blank;
    let (lid, whole) = ctx.lid.moved(ctx.dark_for.any());
    ctx.lid = lid;
    if whole {
        ctx.damage.mark_full(ctx.width, ctx.height);
        crate::say::say_display(
            ctx,
            if blank { "blanked after idle on" } else { "woken by input on" },
        );
    }
    respond::status(sender, req, 0, tx)
}
