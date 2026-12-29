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

//! The chords the input router hands the shell over whatever window has
//! focus: Ctrl+Alt+Esc, Ctrl+Alt+T, Alt+Tab, Super+L, Super+Space (the
//! Launchpad, or with no dock the menu bar opened to the keyboard) and Super
//! with an arrow (the focused window on a half, full screen, or back).

use crate::server::handlers::escape_chord as escape;
use crate::server::handlers::switch_key;
use crate::state::Context;

/// Answer the press of a chord; whether the key was one.
pub(super) fn chord(ctx: &mut Context, kind: u16, code: u32, flags: u16) -> bool {
    if escape::is_reserved_chord(kind, code, flags) {
        escape::bring_process_manager(ctx);
        return true;
    }
    // Ctrl+Alt+T and Alt+Tab are swallowed while a prompt holds the trusted
    // band, never typed into it and never moving a window over it.
    let held = !escape::opens_terminal(ctx.trusted.band.up);
    if escape::is_terminal_chord(kind, code, flags) {
        if !held {
            escape::bring_terminal(ctx);
        }
        return true;
    }
    if escape::is_lock_chord(kind, code, flags) {
        crate::server::lock::say_why(ctx, crate::state::lock::words::BY_CHORD_LINE);
        crate::server::lock::lock_now(ctx);
        return true;
    }
    if escape::is_launchpad_chord(kind, code, flags) {
        // The Launchpad is that of the dock; without it the chord opens the
        // menu bar to the keyboard, its Go menu the apps a Launchpad would show.
        #[cfg(feature = "desktop-dock")]
        if !held {
            crate::server::handlers::spotlight_toggle::toggle(ctx);
        }
        #[cfg(not(feature = "desktop-dock"))]
        if !held {
            crate::server::handlers::menubar_key::toggle(ctx);
        }
        return true;
    }
    if escape::is_trace_chord(kind, code, flags) {
        crate::server::handlers::frame_trace::toggle(ctx);
        return true;
    }
    if let Some(side) = escape::snap_side(kind, code, flags) {
        if !held {
            crate::server::handlers::snap_key::snap(ctx, side);
        }
        return true;
    }
    if escape::is_switch_chord(kind, code, flags) {
        if !held {
            switch_key::switch(ctx, flags);
        }
        return true;
    }
    false
}
