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
//! console: two segments, the one in front lit on the accent wash and the
//! other muted, and the key that steps between them written beside. It is
//! the first thing in the bar, so it always says where the window is.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::SPACE;
use nonos_toolkit::widgets::{Ink, Label, Rect, Tabs};

const SEGMENTS: [&str; 2] = ["WORLD", "CONSOLE"];
const HINT: &str = "Ctrl+`";

fn segments(world: bool) -> Tabs<'static> {
    Tabs::new(&SEGMENTS, if world { 0 } else { 1 })
}

fn gap() -> u32 {
    scale().px(u32::from(SPACE.sm))
}

/// Room the switch and its hint take; tabs start after it.
pub fn switch_w() -> u32 {
    let (seg, hint) = (segments(true).size().0, Label::new(HINT).size().0);
    seg.saturating_add(hint).saturating_add(gap().saturating_mul(2))
}

/// Draw the switch with the world (`world`) or the console in front.
pub fn draw_switch(fb: &mut PaintBuffer, world: bool) {
    let h = fb.height;
    let strip = segments(world);
    let seg = strip.size().0;
    strip.draw(fb, Rect { x: 0, y: 0, w: seg, h });
    let hint = Label::new(HINT).ink(Ink::Muted);
    hint.draw(fb, Rect { x: seg.saturating_add(gap()), y: 0, w: hint.size().0, h });
}

/// Which segment `(x, y)` is on in a bar `h` tall: Some(true) the world,
/// Some(false) the console.
pub fn switch_hit(x: i32, y: i32, h: u32) -> Option<bool> {
    let strip = segments(true);
    strip.hit(Rect { x: 0, y: 0, w: strip.size().0, h }, x, y).map(|i| i == 0)
}
