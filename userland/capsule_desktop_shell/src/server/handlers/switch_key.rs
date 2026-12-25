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

//! Alt+Tab, which the input router hands only to the shell: each press
//! focuses the next window in the order they last had focus (Shift+Alt+Tab,
//! the one before), and the strip shows the run's windows for a moment.

use nonos_libc::mk_uptime_ms;

use super::escape_chord::close_chrome;
use super::launcher_request::focus_pid;
use alloc::vec::Vec;

use nonos_libc::slice::debug_held::debug_line_if_held;

use crate::render::switch::geometry::caption;
use crate::render::switch::name;
use crate::state::ctx::switch::ORDER_MAX;
use crate::state::Context;

/// The Shift bit of a key event's modifier flags, as app_skeleton names it.
const MOD_SHIFT: u16 = nonos_app_skeleton::MOD_SHIFT;

pub fn switch(ctx: &mut Context, flags: u16) {
    let (now, back) = (mk_uptime_ms(), flags & MOD_SHIFT != 0);
    let was = crate::render::switch::strip_area(ctx);
    // A window whose process has gone takes no focus: it is forgotten as its
    // close would have been, and the press goes on to the next one.
    for _ in 0..ORDER_MAX {
        let Some(w) = ctx.switch.step(now, back) else { break };
        if focus_pid(w.0) {
            break;
        }
        ctx.switch.closed(w);
    }
    // Menus and the Launchpad close, and the strip is painted: the whole
    // chrome when one of them was up, else the strip's band alone, where it
    // was and where it is (server/repaint.rs repaint_strip). The focus that
    // follows is shown when the window manager says it moved.
    match close_chrome(ctx) {
        true => crate::server::repaint::repaint(ctx),
        false => crate::server::repaint::repaint_strip(ctx, was),
    }
    say(ctx);
}

const TAG: &[u8] = b"[SWITCH] ";

/// The window the run is on, said on the held log in the words the strip
/// shows under its row, for a screen reader: its name, and which of them all.
fn say(ctx: &Context) {
    let Some(run) = ctx.switch.session.as_ref() else { return };
    let (windows, at) = run.shown();
    let Some(&w) = windows.get(at) else { return };
    let words = caption(name(ctx, w), at, windows.len());
    let mut line = Vec::with_capacity(TAG.len() + words.len() + 1);
    line.extend_from_slice(TAG);
    line.extend_from_slice(words.as_bytes());
    line.push(b'\n');
    debug_line_if_held(&line);
}
