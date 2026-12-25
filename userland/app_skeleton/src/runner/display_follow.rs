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

//! A window kept on the canvas when it changes size (canvas_rule.rs): asked
//! every `LOOK_MS`, between frames. A window that only has to move is moved
//! as a drag moves it; one that must also shrink, or a full-screen one, is
//! drawn whole at its new rect first, as a resize is. The window manager is
//! told where it now stands. A minimised window is left: it is brought back
//! on screen when it is shown again (window_ops/restore.rs), and so is the
//! rect a full-screen window goes back to.

use nonos_libc::mk_uptime_ms;

use crate::app::App;
use crate::clients::wm::WindowPlacement;
use crate::clients::{compositor, wm};
use crate::discover::Peers;
use crate::log_line::{say, Line};

use super::boot::BootedApp;
use super::canvas_rule::{back_on, full_on};
use super::reopen::reopen;
use super::request_id::next;

const APP_LAYER_Z: u32 = 2;

pub(super) fn follow_display<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
) {
    let now = mk_uptime_ms();
    if !booted.primed || !booted.seen.due(now) {
        return;
    }
    let Ok(di) = compositor::display_info(peers.compositor, next(request_id)) else {
        booted.seen.unanswered(now);
        return;
    };
    if !booted.seen.saw(now, (di.width, di.height)) || booted.minimized || booted.drag.active {
        return;
    }
    let b = &booted.binding;
    let rect = (b.x, b.y, b.width, b.height);
    let opened = (booted.manifest.width, booted.manifest.height);
    let band = wm::bottom_band(peers.wm, next(request_id)).unwrap_or(0);
    if booted.maximized {
        booted.saved =
            back_on(booted.saved, opened, di.width, di.height, band).unwrap_or(booted.saved);
    }
    let want = match booted.maximized {
        true => full_on(rect, di.width, di.height),
        false => back_on(rect, opened, di.width, di.height, band),
    };
    let Some(to) = want else { return };
    let moved = match (to.2, to.3) == (rect.2, rect.3) {
        true => move_to(booted, peers, request_id, (to.0, to.1)),
        false => resize_to(booted, peers, request_id, to),
    };
    let said: &[u8] = match moved {
        true => b": brought back on the display after it changed size",
        false => b": the display changed size and the window could not follow",
    };
    let _ = say(&Line::new(b"window").text(said));
}

/// The window shown at `(x, y)` at its size, as a drag step shows it.
fn move_to<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
    (x, y): (u32, u32),
) -> bool {
    let b = &booted.binding;
    let (w, h, handle) = (b.width, b.height, b.surface_handle());
    let rid = next(request_id);
    if compositor::scene_submit(peers.compositor, rid, handle, x, y, w, h, APP_LAYER_Z).is_err() {
        return false;
    }
    let _ = wm::window_move(peers.wm, next(request_id), booted.manifest.window_id, x, y);
    (booted.binding.x, booted.binding.y) = (x, y);
    true
}

/// The window drawn whole at `to` before it is shown there.
fn resize_to<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
    to: (u32, u32, u32, u32),
) -> bool {
    let (x, y, width, height) = to;
    let placement = WindowPlacement { x, y, width, height };
    let full = booted.maximized;
    if !reopen(booted, peers, request_id, placement, full) {
        return false;
    }
    let id = booted.manifest.window_id;
    let rid = next(request_id);
    let _ = match full {
        true => wm::window_maximize(peers.wm, rid, id, to, true),
        false => wm::window_place(peers.wm, rid, id, placement),
    };
    true
}
