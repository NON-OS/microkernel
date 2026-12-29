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

use super::dock_hooks;
use crate::state::wm_notice::{decode_wm_notice, place_of, WmEvent};
use crate::state::TOAST_WINDOW_ID;
use crate::state::{app_of_window, focus_moved, take_forgotten, Context, LAUNCHER_APPS};
use nonos_app_skeleton::log_line::say;

pub fn handle(ctx: &mut Context, buf: &[u8]) -> bool {
    let Some(notice) = decode_wm_notice(buf) else {
        return false;
    };
    let Some(notice) = notice else {
        return true;
    };
    let (owner_pid, window_id) = (notice.owner_pid, notice.window_id);
    if dock_hooks::is_dock_window(window_id) || window_id == TOAST_WINDOW_ID {
        return true;
    }
    super::wm_notify_switch::note(ctx, owner_pid, window_id, notice.event);
    // A full-screen window shown or gone hides or brings back the dock, for
    // any app's window, in the launcher table or not; the dock's sync after
    // this batch draws it and opens or closes its window.
    match notice.event {
        WmEvent::FullScreen(on) => {
            dock_hooks::full_screen(&mut ctx.taskbar, owner_pid, window_id, on);
            let label = label_of(ctx, owner_pid, window_id);
            let _ = say(&super::window_line::full_screen(label, owner_pid, window_id, on));
            return true;
        }
        WmEvent::Closed => {
            dock_hooks::full_screen(&mut ctx.taskbar, owner_pid, window_id, false);
            // Named before the track below forgets the window, or from the
            // window forgotten when its process ended first (a kill).
            let label = label_of(ctx, owner_pid, window_id).or_else(|| {
                take_forgotten(&mut ctx.taskbar, owner_pid, window_id)
                    .and_then(|i| LAUNCHER_APPS.get(i))
                    .map(|a| a.label)
            });
            let _ = say(&super::close_line::closed(label, owner_pid, window_id));
        }
        WmEvent::Focused => {
            // A window the shell saw open is named by its open; any other
            // (a Linux window, an app outside the launcher table) by the
            // registry, as before.
            let app = app_of_window(&ctx.taskbar, owner_pid, window_id)
                .or_else(|| super::handlers::instances::app_of_pid(owner_pid));
            if focus_moved(&mut ctx.taskbar, app) {
                super::repaint::repaint_focus(ctx);
            }
            return true;
        }
        WmEvent::Opened => {}
    }
    // The dock's window is never raised: the shell draws the dock in its
    // chrome band, over every application window, and the window manager
    // ranks the shell's popup windows over every other window whatever their
    // z, so what is drawn on top and what a press there reaches stay one.
    let opened = notice.event == WmEvent::Opened;
    super::wm_notify_track::track(ctx, owner_pid, window_id, opened);
    if opened {
        // Named once the track above knows the window.
        let label = label_of(ctx, owner_pid, window_id);
        let at = place_of(buf).unwrap_or((0, 0));
        let _ = say(&super::window_line::opened(label, owner_pid, window_id, at));
    }
    true
}

/// The launcher's label for `pid`'s window `window_id`, if the shell saw it
/// open.
fn label_of(ctx: &Context, owner_pid: u32, window_id: u32) -> Option<&'static [u8]> {
    let app = app_of_window(&ctx.taskbar, owner_pid, window_id);
    app.and_then(|i| LAUNCHER_APPS.get(i)).map(|a| a.label)
}
