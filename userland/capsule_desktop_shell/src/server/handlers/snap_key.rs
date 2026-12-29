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

//! Super and an arrow, which the input router hands only to the shell: the
//! app window that holds focus is sent the snap frame (app_skeleton runner
//! control_frame.rs OP_SNAP_SELF), and the app puts its own window on the
//! left or right half of the work area, full screen, or back, as it places
//! itself for the scene (scene.rs). With no app window focused, or one whose
//! process has gone, the press does nothing; menus and the Launchpad close,
//! as for every chord that moves a window.

use nonos_libc::ipc_send_to_pid;

use super::escape_chord::close_chrome;
use crate::server::repaint::repaint;
use crate::state::snap_frame::snap_frame;
use crate::state::Context;

pub fn snap(ctx: &mut Context, side: u32) {
    let Some((pid, _)) = ctx.switch.focus() else { return };
    if close_chrome(ctx) {
        repaint(ctx);
    }
    let _ = ipc_send_to_pid(pid, &snap_frame(side));
}
