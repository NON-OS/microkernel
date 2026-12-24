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
//! With no dock the Terminal is always one step away. It opens once the
//! person is in (state/login_terminal.rs), and a press on the brand at the
//! menu bar's left brings it forward from then on, raising its window or
//! opening one, as Ctrl+Alt+T does. With the dock its tile does both, the
//! brand brings up the dock instead, and nothing here runs.

use crate::state::Context;

#[cfg(not(feature = "desktop-dock"))]
pub fn at_login(ctx: &mut Context) {
    let clear = !ctx.lock.screen.covers() && ctx.lock.choose.is_none() && ctx.links.wm_notify_ready;
    let live = ctx.pending.live_prompt;
    let at_work = ctx.taskbar.open.contains(&true);
    if ctx.pending.login_terminal.due(clear, live, at_work) {
        super::handlers::escape_chord::bring_terminal(ctx);
    }
}

#[cfg(feature = "desktop-dock")]
pub fn at_login(_ctx: &mut Context) {}

/// A press on the brand: the Terminal brought forward. False for a press
/// anywhere else on the bar.
#[cfg(not(feature = "desktop-dock"))]
pub fn brand_press(ctx: &mut Context, px: u32, py: u32) -> bool {
    if !crate::render::topbar::brand_hit(px, py) {
        return false;
    }
    super::handlers::escape_chord::bring_terminal(ctx);
    true
}
