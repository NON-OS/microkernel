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

//! Super and an arrow, passed on by the desktop shell (control_frame.rs
//! OP_SNAP_SELF): the window put on the left or right half of the work area,
//! full screen as the green button makes it, or back (snap_rule.rs). A half
//! is drawn whole at its rect before it is shown and the window manager told
//! the origin and size in one call, as an asked rect is (rect_follow.rs);
//! out of full screen it is told the window no longer is, so the shell gives
//! the dock back. A minimised window does not move.

use crate::app::App;
use crate::clients::wm::WindowPlacement;
use crate::clients::{compositor, wm};
use crate::discover::Peers;
use crate::log_line::{say, Line};

use super::super::boot::BootedApp;
use super::super::chrome::{quarters_for, work_area};
use super::super::reopen::reopen;
use super::super::request_id::next;
use super::super::snap_rule::{Rect, Side, Snap};
use super::toggle;

pub(in crate::runner) fn apply_snap<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
    side: Side,
) {
    if booted.minimized {
        return;
    }
    let Ok(di) = compositor::display_info(peers.compositor, next(request_id)) else { return };
    let band = wm::bottom_band(peers.wm, next(request_id)).unwrap_or(0);
    let work =
        (work_area(di.width, di.height, band), quarters_for(di.width, di.height), booted.least);
    let b = &booted.binding;
    let now = (b.x, b.y, b.width, b.height);
    let (saved, maximized) = (booted.saved, booted.maximized);
    match booted.asks.snap.step(side, now, saved, maximized, work) {
        Snap::Stay => {}
        Snap::Toggle => {
            // The person's choice, as green is: a later ask of the app does
            // not undo it (full_screen_ask.rs).
            booted.asks.full.person_chose();
            toggle(booted, peers, request_id);
        }
        Snap::Place(to) => place(booted, peers, request_id, to),
    }
}

fn place<A: App>(booted: &mut BootedApp<A>, peers: &Peers, request_id: &mut u32, to: Rect) {
    let (x, y, width, height) = to;
    let placement = WindowPlacement { x, y, width, height };
    let was_full = booted.maximized;
    if !reopen(booted, peers, request_id, placement, false) {
        say(&Line::new(b"window").text(b": the half asked for was refused; it keeps its place"));
        return;
    }
    let (rid, id) = (next(request_id), booted.manifest.window_id);
    if was_full {
        booted.asks.full.person_chose();
        let _ = wm::window_maximize(peers.wm, rid, id, to, false);
    } else {
        let _ = wm::window_place(peers.wm, rid, id, placement);
    }
}
