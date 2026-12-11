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

//! OP_LAUNCH: one label, opened or brought forward, answered with what it
//! came to and the words of the shell. A launch that opens nothing says the same
//! line on the screen as in the reply.

use alloc::vec::Vec;

use nonos_launch_proto::{read_launch_request, write_launch_reply, Status, LAUNCH_REPLY_MAX};

use super::installed::installed;
use super::sender::from_terminal_window;
use super::targets::{app, tool, NOT_LAUNCHABLE};
use crate::protocol::{Request, E_INVAL, E_PERM, HDR_LEN, STATUS_LEN};
use crate::server::respond;
use crate::state::{Context, LAUNCHER_APPS, TOOL_APPS};

pub fn handle(ctx: &mut Context, sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if !from_terminal_window(ctx, sender_pid) {
        let _ = respond::status(sender_pid, req, E_PERM, tx);
        return;
    }
    // Typed by a person in a Terminal window (sender.rs checks the window):
    // the app it opens may take focus. The grant names only that app.
    crate::state::person_input::pressed(nonos_libc::mk_uptime_ms());
    let Ok(label) = read_launch_request(body) else {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    };
    let (status, words) = launch(ctx, label);
    let mut reply = [0u8; LAUNCH_REPLY_MAX];
    let Ok(n) = write_launch_reply(&mut reply, status, &words) else {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    };
    let mut frame = [0u8; HDR_LEN + STATUS_LEN + LAUNCH_REPLY_MAX];
    let _ = respond::payload(sender_pid, req, &reply[..n], &mut frame);
}

fn launch(ctx: &mut Context, label: &[u8]) -> (Status, Vec<u8>) {
    if let Some(i) = LAUNCHER_APPS.iter().position(|a| a.label == label) {
        return app(ctx, i);
    }
    if let Some(t) = TOOL_APPS.iter().find(|t| t.label == label) {
        return tool(ctx, t.label);
    }
    if let Some(name) = ctx.store_apps.installed_apps.iter().find(|n| n.as_slice() == label) {
        let name = name.clone();
        return installed(ctx, name);
    }
    (Status::Refused, NOT_LAUNCHABLE.to_vec())
}
