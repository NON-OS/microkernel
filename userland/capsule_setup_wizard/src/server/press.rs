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

//! What an event of the input router does to the screen shown: a key goes
//! to it, a click or a touch does what the row or the key under it says,
//! and the wheel moves through a list.

use nonos_brand::screen::spots::Press;
use nonos_libc::{
    InputEvent, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_KEY_DOWN, INPUT_KIND_TOUCH, INPUT_KIND_WHEEL,
};

use crate::keyless::SHIFT;
use crate::render::screens;
use crate::state::Context;

use super::order::LOCK;
use super::step::{Outcome, KEY_DOWN, KEY_UP};

/// The first button, the left one unless a person swapped them.
const PRIMARY: u32 = 1;

/// What the event comes to, or none when it says nothing to this screen.
pub fn outcome(ctx: &mut Context, ev: &InputEvent) -> Option<Outcome> {
    let press = match ev.kind {
        INPUT_KIND_KEY_DOWN => {
            ctx.keyless.key();
            // The passphrase takes no chord, as the lock that asks it back
            // takes none: one rule for both (nonos_lock::rules::chord).
            if ctx.step == LOCK && nonos_lock::rules::chord(ev.flags) {
                return None;
            }
            Press::Key(ev.code)
        }
        INPUT_KIND_BUTTON_DOWN if ev.code == PRIMARY => {
            ctx.keyless.pointer();
            ctx.spots.at(ev.x, ev.y)?
        }
        INPUT_KIND_TOUCH => {
            ctx.keyless.pointer();
            ctx.spots.at(ev.x, ev.y)?
        }
        INPUT_KIND_WHEEL if listed(ctx) => Press::Row(-ev.delta_y.signum()),
        _ => return None,
    };
    match press {
        Press::Key(SHIFT) => {
            ctx.keyless.shift = !ctx.keyless.shift;
            Some(Outcome::Stay)
        }
        Press::Key(code) => Some(screens::on_key(ctx, code)),
        Press::Row(0) => None,
        Press::Row(by) => {
            let code = if by < 0 { KEY_UP } else { KEY_DOWN };
            for _ in 0..by.unsigned_abs() {
                let _ = screens::on_key(ctx, code);
            }
            Some(Outcome::Stay)
        }
    }
}

/// Whether the screen shows a list to move through.
fn listed(ctx: &Context) -> bool {
    ctx.spots.all().iter().any(|s| matches!(s.press, Press::Row(_)))
}
