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

//! An input frame from the router: checked, then the secure attention
//! chord first, keys, the wheel, a drag release, motion and presses.

use crate::protocol::{read_u16, read_u32};
use crate::server::handlers;
use crate::state::input_source_rule::Routed;
use crate::state::Context;
use nonos_libc::{INPUT_KIND_BUTTON_DOWN, INPUT_KIND_KEY_DOWN, INPUT_KIND_TOUCH, INPUT_KIND_WHEEL};

pub fn handle(ctx: &mut Context, by: Routed, buf: &[u8]) -> bool {
    if buf.len() < 40 || read_u32(buf, 0) != Some(0x4E49_4E50) {
        return false;
    }
    if read_u16(buf, 4) != Some(1) {
        return true;
    }
    // The router auto-lock notice: locked if a passphrase is set, and
    // nothing said when none is.
    if crate::state::router_notice::is_idle_lock(buf) {
        crate::server::lock::lock_idle(ctx);
        return true;
    }
    // Held keys the router gave up: said on the log, a count and no key.
    if crate::state::router_notice::is_keys_given_up(buf) {
        handlers::keys_given_up::say(buf);
        return true;
    }
    // The notice of the router is no event: said, and nothing routed.
    if crate::state::router_notice::is_notice(buf) {
        handlers::bond_notice::say(ctx);
        return true;
    }
    let Some(kind) = read_u16(buf, 8) else {
        return true;
    };
    // The lock screen and the passphrase prompt take every input while up,
    // ahead of everything else the shell does.
    if let Some(done) = crate::server::lock::filter(ctx, by, kind, buf) {
        return done;
    }
    // Ctrl+Alt+Delete and the hidden screen come before anything else the shell does.
    if let Some(done) = super::super::handlers::attention::filter(ctx, kind, buf) {
        return done;
    }
    // The press of a person, past the lock and the attention screen: while the shell
    // handles it, it may grant focus to the one app it opens for it
    // (state/person_input.rs).
    let press = matches!(kind, INPUT_KIND_KEY_DOWN | INPUT_KIND_BUTTON_DOWN | INPUT_KIND_TOUCH);
    if press {
        crate::state::person_input::press_begins();
    }
    let done = route(ctx, by, buf, kind);
    crate::state::person_input::ends();
    done
}

/// A checked event the lock and the attention screen let through.
fn route(ctx: &mut Context, by: Routed, buf: &[u8], kind: u16) -> bool {
    // A key press while an inline rename is active edits the name; keys carry no
    // pointer position, so this is handled before the x/y checks below.
    if kind == INPUT_KIND_KEY_DOWN {
        return super::key::key(ctx, by, buf, kind);
    }
    // The wheel reaches the shell only through its pointer grab, which the
    // Launchpad holds while open; it was dropped here, so the pages could
    // only be turned by their dots.
    if kind == INPUT_KIND_WHEEL {
        crate::server::dock_hooks::wheel(ctx, buf);
        return true;
    }
    super::pointer::pointer(ctx, by, buf, kind)
}
