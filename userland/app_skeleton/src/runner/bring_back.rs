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

//! A window brought onto the canvas as it is now (canvas_rule.rs): moved
//! there as a drag moves it when only its place changes, drawn whole at the
//! new rect first when it must also shrink or is full screen, and the window
//! manager told where it now stands. A display pulled out while the window
//! is open (display_follow.rs) or on the dock (window_ops/restore.rs) brings
//! it back the same way.

use crate::app::App;
use crate::clients::wm::WindowPlacement;
use crate::clients::{compositor, wm};
use crate::discover::Peers;

use super::boot::BootedApp;
use super::canvas_rule::{back_on, full_on, Rect};
use super::reopen::reopen;
use super::request_id::next;

const APP_LAYER_Z: u32 = 2;

/// Where the window is to stand on a `width` by `height` canvas; None where
/// it stays. The rect a full-screen window goes back to is kept on it too.
pub(super) fn target<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
    (width, height): (u32, u32),
) -> Option<Rect> {
    let b = &booted.binding;
    let rect = (b.x, b.y, b.width, b.height);
    let opened = (booted.manifest.width, booted.manifest.height);
    let band = wm::bottom_band(peers.wm, next(request_id)).unwrap_or(0);
    if booted.maximized {
        booted.saved = back_on(booted.saved, opened, width, height, band).unwrap_or(booted.saved);
        return full_on(rect, width, height);
    }
    back_on(rect, opened, width, height, band)
}

/// The window shown at `to`: moved when its size stays, drawn whole first
/// when it does not. False when the compositor did not take it.
pub(super) fn bring_to<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
    to: Rect,
) -> bool {
    let b = &booted.binding;
    match (to.2, to.3) == (b.width, b.height) {
        true => move_to(booted, peers, request_id, (to.0, to.1)),
        false => resize_to(booted, peers, request_id, to),
    }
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
    to: Rect,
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
