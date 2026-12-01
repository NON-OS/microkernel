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

//! The NONOS block banner, the art the build prints, drawn from its full
//! blocks as rectangles: no glyph, so nothing can come out as tofu or smear.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::derive::{mix, opaque};

use crate::term::theme::types::Theme;

pub(crate) const BANNER: [&str; 6] = [
    "███╗   ██╗ ██████╗ ███╗   ██╗ ██████╗ ███████╗",
    "████╗  ██║██╔═══██╗████╗  ██║██╔═══██╗██╔════╝",
    "██╔██╗ ██║██║   ██║██╔██╗ ██║██║   ██║███████╗",
    "██║╚██╗██║██║   ██║██║╚██╗██║██║   ██║╚════██║",
    "██║ ╚████║╚██████╔╝██║ ╚████║╚██████╔╝███████║",
    "╚═╝  ╚═══╝ ╚═════╝ ╚═╝  ╚═══╝ ╚═════╝ ╚══════╝",
];

const CELL_W: u32 = 8; // one block of the art, in logical pixels
const CELL_H: u32 = 15;
const DEPTH: u32 = 3; // how far the side falls back, down and to the right
/// What the face is lit towards and the side falls back towards.
const WHITE: u32 = u32::MAX;
const BLACK: u32 = 0;

// Draw the banner at (x, y), inside `right`, as the emblem is drawn: the face
// lit from above, the side in shadow in place of the art's box strokes.
// Returns the y below it, or `y` unchanged when too wide and left out.
pub fn draw_banner(fb: &mut PaintBuffer, x: i32, y: i32, right: i32, t: &Theme) -> i32 {
    let s = scale();
    let (cw, ch_h, depth) = (s.px(CELL_W), s.px(CELL_H), s.px(DEPTH));
    let cols = BANNER.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    if x + cols * cw as i32 + depth as i32 > right || x < 0 || y < 0 {
        return y;
    }
    let side = opaque(mix(t.accent, BLACK, 150));
    for pass in 0..2 {
        for (r, line) in BANNER.iter().enumerate() {
            let top = opaque(mix(t.accent, WHITE, 90 - r as u8 * 18));
            for (c, ch) in line.chars().enumerate() {
                if ch != '\u{2588}' {
                    continue;
                }
                let (cx, cy) = (x as u32 + c as u32 * cw, y as u32 + r as u32 * ch_h);
                if pass == 0 {
                    fb.fill_rect(cx + depth, cy + depth, cw, ch_h, side);
                } else {
                    fb.fill_rect(cx, cy, cw, ch_h, top);
                }
            }
        }
    }
    y + (BANNER.len() as u32 * ch_h + depth) as i32
}
