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
//! drawn whole at its new rect first, as a resize is (bring_back.rs). The
//! window manager is told where it now stands. A minimised window is left:
//! it is brought back on screen the same way when it is shown again
//! (window_ops/restore.rs), and so is the rect a full-screen window goes
//! back to.

use nonos_libc::mk_uptime_ms;

use crate::app::App;
use crate::clients::compositor;
use crate::discover::Peers;
use crate::log_line::{say, Line};

use super::boot::BootedApp;
use super::bring_back::{bring_to, target};
use super::request_id::next;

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
    let Some(to) = target(booted, peers, request_id, (di.width, di.height)) else { return };
    let said: &[u8] = match bring_to(booted, peers, request_id, to) {
        true => b": brought back on the display after it changed size",
        false => b": the display changed size and the window could not follow",
    };
    let _ = say(&Line::new(b"window").text(said));
}
