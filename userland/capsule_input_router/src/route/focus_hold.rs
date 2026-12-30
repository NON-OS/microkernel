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

//! Keys held while the focus is not known, the window manager's focus
//! notice taken from the inbox, and the held keys given to the window
//! focused once it is known (state/focus_hold.rs).

use nonos_libc::{mk_uptime_ms, InputEvent};

use crate::state::focus_hold::{heard, Ended, Heard, Step};
use crate::state::Context;

use super::pointer::shell_pid;

/// Hold `event` until the focus is known; nothing is delivered now.
pub fn hold_key(ctx: &mut Context, event: &InputEvent) -> u32 {
    let now = mk_uptime_ms().max(0) as u64;
    if !ctx.held_keys.hold(*event, now) {
        ctx.record(0);
        ctx.keys_given_up = ctx.keys_given_up.saturating_add(1);
    }
    0
}

/// Whether `frame`, from `sender`, was the window manager's notice, taken
/// here: a focus it names is the router's to follow, and the held keys'.
pub fn take_notice(ctx: &mut Context, sender: u32, frame: &[u8]) -> bool {
    match heard(ctx.wm_notices, sender, frame) {
        Heard::NotOne => false,
        Heard::Other => true,
        Heard::Focus(pid) => {
            ctx.last_focus_pid = pid;
            ctx.held_keys.heard(pid);
            true
        }
    }
}

/// Move the held keys on: given once the focus is known, the window
/// manager asked again while it is not, given up past the hold. How they
/// ended, when they did.
pub fn pump(ctx: &mut Context) -> Option<Ended> {
    let ended = step(ctx);
    if ended.is_some() {
        tell_given_up(ctx);
    }
    ended
}

/// The shell told of held keys given up since it was last told, if any.
/// A key press the router could not hand to anyone: the send was refused or
/// no one takes keys under that pid. Counted with the held keys given up,
/// and the shell told at once, as at the end of a hold.
pub fn gave_up(ctx: &mut Context) {
    ctx.keys_given_up = ctx.keys_given_up.saturating_add(1);
    tell_given_up(ctx);
}

fn tell_given_up(ctx: &mut Context) {
    let now = ctx.keys_given_up.saturating_sub(ctx.keys_told);
    if now == 0 {
        return;
    }
    let shell = shell_pid(ctx);
    if super::notice::tell_keys_given_up(shell, now, ctx.keys_given_up) {
        ctx.keys_told = ctx.keys_given_up;
    }
}

fn step(ctx: &mut Context) -> Option<Ended> {
    let now = mk_uptime_ms().max(0) as u64;
    match ctx.held_keys.step(now) {
        Step::Wait => None,
        Step::Give(focused) => {
            let pid = super::key_target::press_target(focused, shell_pid(ctx));
            Some(give(ctx, pid, now))
        }
        Step::Ask => match super::focus_now::focus_now(ctx) {
            Some(pid) => Some(give(ctx, pid, now)),
            None => {
                ctx.held_keys.asked(now);
                None
            }
        },
        Step::Expire => {
            let (_, keys) = ctx.held_keys.take();
            for _ in 0..keys {
                ctx.record(0);
            }
            ctx.keys_given_up = ctx.keys_given_up.saturating_add(keys as u32);
            Some(Ended::Dropped { keys })
        }
    }
}

fn give(ctx: &mut Context, pid: u32, now: u64) -> Ended {
    let ms = ctx.held_keys.waited(now);
    let (keys, n) = ctx.held_keys.take();
    for event in &keys[..n] {
        super::keyboard::deliver_to(ctx, pid, event);
    }
    Ended::Given { keys: n, ms }
}
