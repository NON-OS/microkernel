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

//! What a label opens: an app or a tool, each by the path the menus and the
//! Launchpad take for it, and the words said of it (installed.rs for an
//! installed app).

use alloc::vec::Vec;

use nonos_launch_proto::Status;

use crate::server::handlers::launcher_request::{self, LaunchOutcome};
use crate::state::open_arg::{tool_command, TERMINAL};
use crate::state::{go_step, Context, GoStep, LAUNCHER_APPS};

/// A label that names nothing the list holds.
pub(super) const NOT_LAUNCHABLE: &[u8] = b"Not a launchable name";

/// An app of the desktop's: its window raised when it has one, as the Go
/// menu does, else opened as the menus open it.
pub(super) fn app(ctx: &mut Context, index: usize) -> (Status, Vec<u8>) {
    let app = &LAUNCHER_APPS[index];
    if let GoStep::Focus(i) = go_step(&ctx.taskbar, Some(index)) {
        if launcher_request::focus_app(ctx, i) == LaunchOutcome::Focused {
            return (Status::Raised, said(app.label, b" brought forward"));
        }
    }
    match crate::apps_off::open_said(ctx, app.service) {
        (LaunchOutcome::Failed, Some(line)) => (Status::Refused, line),
        (LaunchOutcome::Failed, None) => (Status::Refused, said(app.label, b" did not open")),
        _ => (Status::Opened, said(app.label, b" is opening")),
    }
}

/// A tool: its command handed to a Terminal, as its Launchpad tile does.
pub(super) fn tool(ctx: &mut Context, label: &[u8]) -> (Status, Vec<u8>) {
    let Some(line) = tool_command(label) else {
        return (Status::Refused, NOT_LAUNCHABLE.to_vec());
    };
    if super::super::hand_over::hand_command(ctx, line) == LaunchOutcome::Failed {
        let line = crate::apps_off::toast_failed(ctx, TERMINAL, crate::server::toast_clock::now());
        return (Status::Refused, line);
    }
    (Status::Opened, said(label, b" runs in the Terminal"))
}

pub(super) fn said(head: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut line = Vec::with_capacity(head.len() + tail.len());
    line.extend_from_slice(head);
    line.extend_from_slice(tail);
    line
}
