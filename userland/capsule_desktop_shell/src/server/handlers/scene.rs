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

//! OP_SCENE, on a development image built with scene-direct: a Terminal
//! window asks for the window of a running app placed to an exact rectangle,
//! the same at every take of a composed screenshot. The body is the request
//! line (state/scene/parse.rs); the label names an app as the launch list
//! does, and its first live instance that holds a window here is sent the
//! OP_PLACE_SELF control frame (state/scene/frame.rs), as the launch path
//! sends OP_FOCUS_SELF, so the app moves and resizes its own surface. The
//! answer is the status alone: 0 once the frame is sent, or E_PERM, E_INVAL,
//! E_NOENT, or E_BUSY when the app inbox is full.

use nonos_libc::ipc_send_to_pid;

use crate::protocol::{Request, E_BUSY, E_INVAL, E_NOENT, E_PERM};
use crate::server::handlers::instances::each_live_pid;
use crate::server::handlers::launch_by_name::sender::from_terminal_window;
use crate::server::respond;
use crate::state::scene::ask::{ask, Refused};
use crate::state::scene::frame::place_frame;
use crate::state::scene::parse::{Rect, Scene};
use crate::state::{Context, LAUNCHER_APPS};

pub fn handle(ctx: &mut Context, sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let status = match ask(from_terminal_window(ctx, sender_pid), body) {
        Err(Refused::NotTerminal) => E_PERM,
        Err(Refused::Line(_)) => E_INVAL,
        Ok(Scene::Place(label, rect)) => place(ctx, label, rect),
    };
    let _ = respond::status(sender_pid, req, status, tx);
}

fn place(ctx: &Context, label: &[u8], rect: Rect) -> i32 {
    let Some(app) = LAUNCHER_APPS.iter().find(|a| a.label == label) else {
        return E_NOENT;
    };
    let holds = |pid: u32| ctx.taskbar.windows.iter().any(|w| w.pid == pid);
    let mut target = None;
    each_live_pid(app.service, |pid| {
        let held = holds(pid);
        if held {
            target = Some(pid);
        }
        held
    });
    match target {
        Some(pid) => sent(ipc_send_to_pid(pid, place_frame(rect).as_ref())),
        None => E_NOENT,
    }
}

/// The status of a send that returned `rc`: a full inbox is E_BUSY, and a
/// process gone since it was looked up is E_NOENT.
fn sent(rc: i64) -> i32 {
    match rc {
        0.. => 0,
        rc if rc == i64::from(E_BUSY) => E_BUSY,
        _ => E_NOENT,
    }
}
