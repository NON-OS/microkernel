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

//! A bar icon's tooltip: its words on one line in the shared `Tooltip`,
//! opened below the icon and kept on the screen. The painter and the repaint
//! both place it here, so the part composed again is the part drawn.

use nonos_toolkit::widgets::{Rect, Surface, Tooltip};

/// The widest the tooltip grows, in logical pixels: the longest words a bar
/// icon has (the battery low off the charger, with the longest time left it
/// says, under 825 at the largest text size), read whole, never cut with `…`
/// (desktop_proofs/tests/chrome_goldens.rs).
pub const TIP_MAX_W: u32 = 880;

fn tooltip(words: &str) -> Tooltip<'_> {
    Tooltip::new(words).below().max_width(TIP_MAX_W)
}

/// Where the tooltip of `words` for the icon at `anchor` lands, inside
/// `bounds`.
pub fn place(words: &str, anchor: Rect, bounds: Rect) -> Rect {
    tooltip(words).place(anchor, bounds)
}

/// Draws the tooltip of `words` for the icon at `anchor`, inside `bounds`.
pub fn draw(fb: &mut impl Surface, words: &str, anchor: Rect, bounds: Rect) {
    let t = tooltip(words);
    t.draw(fb, t.place(anchor, bounds));
}
