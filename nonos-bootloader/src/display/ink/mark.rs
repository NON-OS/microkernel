// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The NØNOS mark: the zero from the kit path, in one flat colour. No glow:
//! the brand draws the mark clean.

use super::zero::{zero, zero_size};
use crate::display::fx::mix;
use crate::display::gop::{get_pixel, put_pixel};

/// The width and height of the zero at this screen class.
pub fn mark_size() -> (u32, u32) {
    zero_size()
}

/// Draw the zero centred on (cx, cy) in `color`. `_glow` is kept for the
/// callers; the mark has none.
pub fn draw_mark(cx: u32, cy: u32, color: u32, _glow: u32) {
    let z = zero();
    let (x0, y0) = (cx.saturating_sub(z.w / 2), cy.saturating_sub(z.h / 2));
    for y in 0..z.h {
        for x in 0..z.w {
            let a = z.at(x, y);
            if a > 0 {
                let (px, py) = (x0 + x, y0 + y);
                put_pixel(px, py, if a >= 255 { color } else { mix(get_pixel(px, py), color, a) });
            }
        }
    }
}
