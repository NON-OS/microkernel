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

//! What one drain asked of the frame loop, in order: keyboard, place, resize,
//! a drag out of full screen, move, a placement the desktop shell asked for,
//! Super and an arrow,
//! then close, minimise or maximise, or restore and repaint: whole or
//! by the damage of the app, or the lit control alone when only that changed.

use crate::app::App;
use crate::discover::Peers;
use crate::log_line::{raised, say};

use super::boot::BootedApp;
use super::hide_steps::paints;
use super::inbox::DrainResult;
use super::repaint::{repaint, repaint_hover};
use super::teardown::close;
use super::window_ops::{
    apply_move, apply_place, apply_place_self, apply_resize, apply_snap, minimize, restore, toggle,
    unmaximize,
};

/// True when the window closed and the frame loop must end.
pub(super) fn apply<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
    result: DrainResult,
) -> bool {
    if let Some(has) = super::focus_change::focus_change(booted.focused, result.focused) {
        booted.app.focus_changed(has);
        booted.focused = has;
    }
    if let Some(p) = result.place {
        apply_place(booted, peers, request_id, p);
    }
    if let Some((rw, rh)) = result.resize_to {
        apply_resize(booted, peers, request_id, rw, rh);
    }
    if let Some(grip) = result.unmaximize {
        unmaximize(booted, peers, request_id, grip);
    }
    if let Some((mx, my)) = result.move_to {
        apply_move(booted, peers, request_id, mx, my);
    }
    if let Some(rect) = result.place_self {
        apply_place_self(booted, peers, request_id, rect);
    }
    if let Some(side) = result.snap {
        apply_snap(booted, peers, request_id, side);
    }
    if result.close {
        // Once the user closes the window we must leave the frame loop no matter
        // what: close() releases and unmaps the surface, so continuing would
        // repaint into freed memory and fault every frame. Break unconditionally
        // and let the outer loop idle until the app is launched again.
        close(peers, booted.manifest.window_id, &booted.binding, request_id);
        return true;
    }
    if result.minimize {
        minimize(booted, peers, request_id);
        return false;
    }
    if result.restore && booted.minimized {
        restore(booted, peers, request_id);
    }
    if result.raised {
        let _ = say(&raised(booted.manifest.title));
    }
    if result.maximize {
        booted.asks.full.person_chose();
        toggle(booted, peers, request_id);
        return false;
    }
    if result.repaint && paints(booted.minimized) {
        repaint(booted, peers, request_id);
    } else if result.hover && paints(booted.minimized) {
        repaint_hover(booted, peers, request_id);
    }
    false
}
