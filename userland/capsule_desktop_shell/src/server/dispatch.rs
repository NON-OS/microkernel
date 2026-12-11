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

use nonos_launch_proto::{OP_LAUNCH, OP_LAUNCH_LIST};

#[cfg(feature = "scene-direct")]
use crate::protocol::OP_SCENE;
use crate::protocol::{
    Request, E_BAD_OP, E_INVAL, OP_ASK_REVIEW, OP_ASK_TRUST_KEY, OP_ASK_UNTRUST_KEY,
    OP_FOCUS_CHILD, OP_HEALTHCHECK, OP_LINUX_WINDOW, OP_LOCK_PROMPT, OP_LOCK_STANDING, OP_NOTIFY,
    OP_OPEN_WITH, OP_RUN_LINUX, OP_SPOTLIGHT_OPEN, OP_TAKE_OPEN_ARG, OP_TRAY_REGISTER,
    OP_TRAY_REMOVE, OP_TRAY_UPDATE,
};
use crate::server::{handlers, respond};
use crate::state::Context;

pub fn dispatch(ctx: &mut Context, sender_pid: u32, req: Request, body: &[u8], tx: &mut [u8]) {
    route(ctx, sender_pid, req, body, tx);
    crate::bench::answered(req.op);
}

fn route(ctx: &mut Context, sender_pid: u32, req: Request, body: &[u8], tx: &mut [u8]) {
    if handlers::settings_relay::relay(ctx, sender_pid, &req, body, tx) {
        return;
    }
    match req.op {
        OP_HEALTHCHECK if body.is_empty() => handlers::health::handle(sender_pid, &req, tx),
        OP_TRAY_REGISTER => handlers::tray_register::handle(ctx, sender_pid, &req, body, tx),
        OP_TRAY_UPDATE => handlers::tray_update::handle(ctx, sender_pid, &req, body, tx),
        OP_TRAY_REMOVE => handlers::tray_remove::handle(ctx, sender_pid, &req, body, tx),
        OP_NOTIFY => handlers::notify::handle(ctx, sender_pid, &req, body, tx),
        #[cfg(feature = "desktop-dock")]
        OP_SPOTLIGHT_OPEN if body.is_empty() => {
            handlers::spotlight_open::handle(ctx, sender_pid, &req, tx)
        }
        // With no dock there is no Launchpad to open: the op is answered as
        // one the shell does not serve, and nothing is drawn.
        #[cfg(not(feature = "desktop-dock"))]
        OP_SPOTLIGHT_OPEN => {
            let _ = respond::status(sender_pid, &req, E_BAD_OP, tx);
        }
        // The request of Another process for an open: its grant is held by the
        // window manager only on the pass of the focus holder (person_input.rs).
        OP_OPEN_WITH => {
            crate::state::person_input::request_begins(sender_pid);
            handlers::open_with::handle(ctx, sender_pid, &req, body, tx);
            crate::state::person_input::ends();
        }
        OP_LAUNCH_LIST => handlers::launch_by_name::list(ctx, sender_pid, &req, body, tx),
        OP_LAUNCH => {
            crate::state::person_input::request_begins(sender_pid);
            handlers::launch_by_name::launch(ctx, sender_pid, &req, body, tx);
            crate::state::person_input::ends();
        }
        OP_RUN_LINUX => handlers::run_linux::handle(ctx, sender_pid, &req, body, tx),
        OP_LINUX_WINDOW => handlers::linux_window::handle(ctx, sender_pid, &req, body, tx),
        #[cfg(feature = "scene-direct")]
        OP_SCENE => handlers::scene::handle(ctx, sender_pid, &req, body, tx),
        OP_LOCK_PROMPT => handlers::lock_prompt::prompt(ctx, sender_pid, &req, body, tx),
        OP_LOCK_STANDING => handlers::lock_prompt::standing(ctx, sender_pid, &req, body, tx),
        OP_FOCUS_CHILD => handlers::focus_child::handle(sender_pid, &req, body, tx),
        OP_ASK_TRUST_KEY | OP_ASK_UNTRUST_KEY => {
            handlers::trust_key::handle(ctx, sender_pid, &req, body, tx)
        }
        OP_ASK_REVIEW => handlers::review_ask::handle(ctx, sender_pid, &req, body, tx),
        OP_TAKE_OPEN_ARG if body.is_empty() => {
            handlers::take_open_arg::handle(ctx, sender_pid, &req, tx)
        }
        _ if body.is_empty() => {
            let _ = respond::status(sender_pid, &req, E_BAD_OP, tx);
        }
        _ => {
            let _ = respond::status(sender_pid, &req, E_INVAL, tx);
        }
    }
}
