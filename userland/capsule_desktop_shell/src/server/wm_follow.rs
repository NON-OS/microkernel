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

//! The shell follows a window manager that init started again: its
//! subscription to the notices is asked again (wm_follow_rule.rs).

use nonos_libc::slice::service::service_lookup_into;

use super::wm_follow_rule::lost;
use crate::state::Context;

/// The port and pid the registry names for the window manager, or zeros.
fn named() -> (u32, u32) {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(b"wm", Some(&mut port), Some(&mut pid)) == 0 {
        (port, pid)
    } else {
        (0, 0)
    }
}

/// The pid the registry names for the window manager, or 0.
pub fn registered() -> u32 {
    named().1
}

/// Mark the subscription to be asked again, at the port the registry names
/// now, when the window manager it was made with is no longer the one the
/// registry names.
pub fn follow(ctx: &mut Context) {
    let (port, pid) = named();
    if ctx.links.wm_notify_ready && lost(ctx.links.wm_subscribed_pid, pid) {
        ctx.links.wm_notify_ready = false;
        ctx.ports.wm_port = port;
    }
}
