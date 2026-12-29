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

//! The control frames of the desktop shell (control_frame.rs reads them):
//! OP_FOCUS_SELF brings the window up here; OP_PLACE_SELF is handed to the
//! frame loop, which places the window through its own move and resize paths
//! (window_ops/place_self.rs); OP_SNAP_SELF too, which puts it on a half of
//! the work area, full screen or back (window_ops/snap.rs).

use crate::clients::wm;
use crate::discover::lookup_service;

use super::control_frame::{decide, Ask};
use super::request_id::next;

const DESKTOP_SHELL: &[u8] = b"desktop_shell";

pub(super) enum ControlOutcome {
    NotControl,
    Handled,
    /// The window restored, raised and asked the keyboard of: `keys` is
    /// whether the WM gave it, so the next key typed lands here.
    FocusSelf {
        keys: bool,
    },
    /// x, y, width, height.
    PlaceSelf(u32, u32, u32, u32),
    /// The side word of Super and an arrow.
    SnapSelf(u32),
}

pub(super) fn handle_control(
    buf: &[u8],
    sender_pid: u32,
    wm_port: u32,
    window_id: u32,
    request_id: &mut u32,
) -> ControlOutcome {
    match decide(buf, || from_desktop_shell(sender_pid)) {
        Ask::NotControl => ControlOutcome::NotControl,
        Ask::Dropped => ControlOutcome::Handled,
        Ask::FocusSelf => {
            let _ = wm::window_restore(wm_port, next(request_id), window_id);
            let _ = wm::window_raise(wm_port, next(request_id), window_id);
            let keys = wm::window_focus(wm_port, next(request_id), window_id).is_ok();
            ControlOutcome::FocusSelf { keys }
        }
        Ask::PlaceSelf(x, y, w, h) => ControlOutcome::PlaceSelf(x, y, w, h),
        Ask::SnapSelf(side) => ControlOutcome::SnapSelf(side),
    }
}

fn from_desktop_shell(sender_pid: u32) -> bool {
    lookup_service(DESKTOP_SHELL).map(|peer| peer.pid == sender_pid).unwrap_or(false)
}
