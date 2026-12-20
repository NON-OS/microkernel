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
//! The named themes held to the body floor. Each keeps its own hues where they
//! read, but as published some fall far under 4.5:1 on their own ground: a Nord
//! line number is 1.7:1, a Dracula comment on the current line 1.9:1. Each text
//! role of the code pane steps towards the text colour only as far as it needs
//! to clear the floor on every ground it is drawn on, so a role that already
//! reads keeps its exact colour. System is worked out to the floor already
//! (system.rs), so this is for the fixed themes alone.

use nonos_toolkit::theme::contrast::{at_least, BODY};
use nonos_toolkit::theme::derive::mix;

use super::fields::Theme;

/// How far, of 255, each step moves towards the text colour.
const STEP: u16 = 8;

/// `ink` moved towards `toward` until it clears the body floor on all of
/// `grounds`, or `toward` itself, the most legible ink the theme has.
fn held_on(ink: u32, toward: u32, grounds: &[u32]) -> u32 {
    let mut t = 0u16;
    loop {
        let c = mix(ink, toward, t as u8);
        if t >= 255 || grounds.iter().all(|&g| at_least(c, g, BODY)) {
            return c;
        }
        t = (t + STEP).min(255);
    }
}

/// `t` with each text role of its code pane held to the floor.
pub(super) fn held(t: Theme) -> Theme {
    let code = [t.background, t.current_line];
    let on_code = |ink| held_on(ink, t.foreground, &code);
    Theme {
        muted: held_on(t.muted, t.foreground, &code[..1]),
        gutter_fg: held_on(t.gutter_fg, t.gutter_cur, &[t.gutter_bg]),
        syn_keyword: on_code(t.syn_keyword),
        syn_string: on_code(t.syn_string),
        syn_comment: on_code(t.syn_comment),
        syn_number: on_code(t.syn_number),
        syn_type: on_code(t.syn_type),
        syn_function: on_code(t.syn_function),
        ..t
    }
}
