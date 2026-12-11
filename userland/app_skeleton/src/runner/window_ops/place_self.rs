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

//! The window placed to the exact rectangle the desktop shell asked for
//! (control_frame.rs OP_PLACE_SELF), through the paths a drag takes, so the
//! compositor layer moves and the window manager is told at each step:
//! resized at its origin, moved, and resized once more when the first resize
//! was held back by the display edge right of or below the old origin. The
//! rectangle is held to the display and the least size of the app as a drag
//! is (min_size.rs), so one that does not fit lands as near as a drag would.

use crate::app::App;
use crate::discover::Peers;

use super::super::boot::BootedApp;
use super::{apply_move, apply_resize};

pub(in crate::runner) fn apply_place_self<A: App>(
    booted: &mut BootedApp<A>,
    peers: &Peers,
    request_id: &mut u32,
    (x, y, w, h): (u32, u32, u32, u32),
) {
    apply_resize(booted, peers, request_id, w, h);
    apply_move(booted, peers, request_id, x, y);
    if (booted.binding.width, booted.binding.height) != (w, h) {
        apply_resize(booted, peers, request_id, w, h);
    }
}
