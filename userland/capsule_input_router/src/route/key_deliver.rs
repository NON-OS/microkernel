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

//! A key or pad button event delivered to the process chosen for it,
//! keeping the press table: a press is remembered so its release follows it, a release takes
//! its entry, and a held key's repeat that now goes elsewhere is first let
//! go where it went down. That window would otherwise hold the key for
//! good, and a client that repeats held keys itself (a Linux app under the
//! Wayland bridge) types it forever.

use nonos_libc::InputEvent;

use crate::state::Context;

use super::deliver::deliver_one;
use super::press_kinds::{is_release, release_of, slot};

pub fn deliver_key(ctx: &mut Context, pid: u32, event: &InputEvent) -> u32 {
    let (is_up, slot) = (is_release(event.kind), slot(event));
    if is_up {
        ctx.key_targets.take(slot);
    } else if let Some(held) = ctx.key_targets.held_by(slot).filter(|&p| p != pid) {
        ctx.key_targets.take(slot);
        release_in(ctx, held, event);
    }
    if !ctx.subscriptions.allows(pid, event.kind) {
        super::recent::note(ctx, pid, event.kind, 0);
        ctx.record(0);
        if !is_up {
            super::focus_hold::gave_up(ctx);
        }
        return 0;
    }
    let delivered = deliver_one(pid, event);
    super::recent::note(ctx, pid, event.kind, delivered);
    if !is_up && delivered != 0 {
        ctx.key_targets.remember(slot, pid);
    }
    if delivered == 0 {
        ctx.forget_pid(pid);
        if !is_up {
            super::focus_hold::gave_up(ctx);
        }
    }
    ctx.record(delivered);
    delivered
}

fn release_in(ctx: &mut Context, pid: u32, press: &InputEvent) {
    let mut release = *press;
    release.kind = release_of(press.kind);
    if ctx.subscriptions.allows(pid, release.kind) && deliver_one(pid, &release) == 0 {
        ctx.forget_pid(pid);
    }
}
