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

//! Power off from the desktop: the menu item and the power key ask, the
//! confirmation is drawn in the trusted band (server/trusted_band.rs), and
//! only the router's "Power Off" sends the request. Every press or key that
//! answers here carries the router's token, which no other sender's message
//! is given (server/runner/drain.rs).

use super::escape_chord::clear_chrome;
use crate::power_off_client::send::{send, Sent};
use crate::server::repaint::repaint;
use crate::state::dialog_keys::Choice;
use crate::state::input_source_rule::Routed;
use crate::state::power_off::{ASKED_LINE, POWERING_OFF, POWER_OFF_FAILED};
use crate::state::system_key::POWER_OFF_UNAVAILABLE;
use crate::state::{Context, NotifyLevel};

/// Put the confirmation up, over menus and the Launchpad, on Cancel.
pub fn ask(ctx: &mut Context) {
    ctx.trusted.power_off.ask();
    ctx.dialog_focus.reset();
    clear_chrome(ctx);
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(ASKED_LINE);
}

/// A press while the confirmation is up is its own (prompt_click.rs), on
/// Power Off or off it.
pub fn click(ctx: &mut Context, by: Routed, px: u32, py: u32) -> bool {
    ctx.trusted.power_off.showing() && super::prompt_click::click(ctx, by, px, py)
}

/// Power Off sends the request; Cancel, Esc or a press outside closes the
/// confirmation and sends nothing.
pub fn answer(ctx: &mut Context, by: Routed, choice: Choice) {
    ctx.dialog_focus.reset();
    let go = ctx.trusted.power_off.answer(by, choice == Choice::Act);
    repaint(ctx);
    let Some(go) = go else { return };
    // Said before the waits, which together may take tens of seconds; the
    // shell runs nothing else until they end, so it stays up through them.
    ctx.toasts.push_held(POWERING_OFF, NotifyLevel::Info, crate::server::toast_clock::now());
    crate::render::sync_toast_layer(ctx);
    // The kept settings and a kept home go to the disk first, each within
    // its own wait, before the disks settle.
    if ctx.ports.policy_port != 0 {
        let _ = nonos_policy_client::keep_now(ctx.ports.policy_port);
    }
    let _ = crate::keep_client::save_now(nonos_serve_wire::save::WHY_POWER_OFF);
    let rid = ctx.issue_request_id();
    let said = match send(go, rid) {
        Sent::Missing => POWER_OFF_UNAVAILABLE,
        Sent::Heard(_) => POWER_OFF_FAILED,
    };
    ctx.toasts.push(said, NotifyLevel::Warn, crate::server::toast_clock::now());
    crate::render::sync_toast_layer(ctx);
}
