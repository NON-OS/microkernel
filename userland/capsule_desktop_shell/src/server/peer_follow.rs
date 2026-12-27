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

//! The shell follows an input router or compositor that init started again
//! (peer_follow_rule.rs): the input subscription and grab are made again with
//! the new router, and the overlays registered again with the new compositor.

use nonos_libc::slice::service::service_lookup_into;

use super::peer_follow_rule::{compositor_step, held_after, input_lost, Compositor};
use crate::state::Context;

/// The port and pid the registry names for `name`, zeros when none.
fn named(name: &[u8]) -> (u32, u32) {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(name, Some(&mut port), Some(&mut pid)) == 0 {
        (port, pid)
    } else {
        (0, 0)
    }
}

/// The router the shell subscribed with is not the one named now: the
/// subscription and the grab are gone with it, and both are asked again of
/// the new one on this tick and the next (on_tick.rs, grabs.rs).
pub fn follow_input(ctx: &mut Context) {
    let (port, pid) = named(b"input_router");
    if input_lost(ctx.links.input_ready, ctx.links.input_subscribed_pid, pid) {
        ctx.links.input_ready = false;
        ctx.links.grab_held = Default::default();
        ctx.ports.input_router_port = port;
    }
}

/// The router the shell subscribes with: recorded only once the subscription
/// is made (subscribe_input.rs, retry_input_subscription.rs).
pub fn input_router_pid() -> u32 {
    named(b"input_router").1
}

/// The compositor named now is not the one the overlays were registered with:
/// they are registered again with it at the canvas they show; the new pid is
/// held only once that is done, so a failed attempt is made again next tick.
pub fn follow_compositor(ctx: &mut Context) {
    let (port, pid) = named(b"compositor");
    match compositor_step(ctx.links.compositor_pid, pid) {
        Compositor::Keep => return,
        Compositor::Adopt => {
            ctx.links.compositor_pid = pid;
            return;
        }
        Compositor::Remake => {}
    }
    ctx.ports.compositor_port = port;
    let made = super::canvas::again(ctx).is_ok();
    ctx.links.compositor_pid = held_after(ctx.links.compositor_pid, pid, made);
}
