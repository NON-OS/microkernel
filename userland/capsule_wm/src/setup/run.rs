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

use nonos_libc::mk_yield;

use super::discover;
use crate::compositor_client::{probe_compositor, query_display_info};
use crate::focus::owed_keys::OwedKeys;
use crate::focus::FocusModel;
use crate::state::display_watch::DisplayWatch;
use crate::state::{Context, Restack, SubscriptionList};
use crate::window::WindowTable;
use crate::z_order::ZStack;

pub fn run() -> Result<Context, &'static str> {
    match run_once() {
        Ok(ctx) => Ok(ctx),
        Err(e) => {
            mk_yield();
            Err(e)
        }
    }
}

fn run_once() -> Result<Context, &'static str> {
    let compositor_port = discover::lookup_compositor_port()?;
    probe_compositor(compositor_port, 1)?;
    let display = query_display_info(compositor_port, 2)?;
    Ok(Context {
        compositor_port,
        display_width: display.width,
        display_height: display.height,
        windows: WindowTable::new(),
        focus: FocusModel::new(),
        z: ZStack::new(),
        subscriptions: SubscriptionList::new(),
        next_request_id: 3,
        input_router_pid: 0,
        restack: Restack::new(),
        owed_keys: OwedKeys::new(),
        pending: crate::protocol::pending_notices::Pending::new(),
        // Read just now: the size above is the compositor at start.
        display: {
            let mut w = DisplayWatch::new();
            w.read(nonos_libc::mk_uptime_ms());
            w
        },
        // Nil until the shell sets one: no dock, no band.
        bottom_band: crate::state::BottomBand::new(),
        grants: crate::focus::Grants::new(),
    })
}
