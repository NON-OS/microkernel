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

//! The switch at the left of the title bar between the world and the
//! console: two segments, the one in front lit in the brand's teal and the
//! other dim, and the key that steps between them written beside. It is
//! the first thing in the bar, so it always says where the window is.

use nonos_app_skeleton::PaintBuffer;

use crate::paint::fit_text::width_of;
use crate::paint::tab_pill::{LABEL_PX, PILL_H, RADIUS};
use crate::paint::tokens::{TAB_ACTIVE, TAB_ACTIVE_EDGE, TAB_IDLE, TAB_IDLE_EDGE};
use crate::paint::tokens::{TOOLBAR_ACTIVE, TOOLBAR_LABEL};

const SEG_W: u32 = 86;
const GAP: u32 = 4;
const HINT: &str = "Ctrl+`";
/// Room the switch and its hint take; tabs start after it.
pub const SWITCH_W: u32 = 2 * SEG_W + GAP + 64;

/// Draw the switch with the world (`world`) or the console in front.
pub fn draw_switch(fb: &mut PaintBuffer, world: bool) {
    for (i, (label, lit)) in [("WORLD", world), ("CONSOLE", !world)].into_iter().enumerate() {
        let x = i as u32 * (SEG_W + GAP);
        let (ground, edge, fg) = match lit {
            true => (TAB_ACTIVE, TAB_ACTIVE_EDGE, TOOLBAR_ACTIVE),
            false => (TAB_IDLE, TAB_IDLE_EDGE, TOOLBAR_LABEL),
        };
        fb.fill_round(x, 0, SEG_W, PILL_H, RADIUS, ground);
        fb.stroke_round(x, 0, SEG_W, PILL_H, RADIUS, 1, edge);
        let tx = x + SEG_W / 2 - width_of(fb, label, LABEL_PX) / 2;
        let ty = (PILL_H / 2) as i32 - (LABEL_PX as i32) / 2;
        fb.text_ttf(tx as i32, ty, label, fg, LABEL_PX);
    }
    let hx = 2 * (SEG_W + GAP) + 6;
    fb.text_ttf(
        hx as i32,
        (PILL_H / 2) as i32 - (LABEL_PX as i32) / 2,
        HINT,
        TOOLBAR_LABEL,
        LABEL_PX,
    );
}

/// Which segment `x` is on: Some(true) the world, Some(false) the console.
pub fn switch_hit(x: u32) -> Option<bool> {
    match x {
        x if x < SEG_W => Some(true),
        x if x >= SEG_W + GAP && x < 2 * SEG_W + GAP => Some(false),
        _ => None,
    }
}
