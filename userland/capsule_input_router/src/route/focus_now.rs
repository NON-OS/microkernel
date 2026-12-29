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

//! The process whose window has focus now, asked of the window manager for
//! each press (`key_target` says what its answer means); None when it did
//! not answer, and the focus is not known (state/focus_hold.rs).

use crate::clients::wm;
use crate::state::Context;

use super::pointer::shell_pid;

pub fn focus_now(ctx: &mut Context) -> Option<u32> {
    let rid = ctx.issue_request_id();
    let focused = wm::query_focus(&mut ctx.wm_port, rid)?;
    ctx.last_focus_pid = focused;
    let shell = shell_pid(ctx);
    Some(super::key_target::press_target(focused, shell))
}
