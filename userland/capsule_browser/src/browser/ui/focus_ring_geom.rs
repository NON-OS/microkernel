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
//! The ink of the duration beside a command block.
//! Where the keyboard's ring is drawn: round the box of the element Tab
//! reached, clear of it, and as four bars clipped to the page area, so a
//! ring part off screen draws only what shows.

use alloc::vec::Vec;

use nonos_toolkit::design::scale::scale;

/// Room the ring keeps from the element it rings, in logical pixels.
pub const GAP: u32 = 2;

/// How far the ring's outer edge stands off the element: the gap, two
/// pixels of accent and a hairline of white.
pub fn ring_pad() -> i32 {
    let s = scale();
    (s.px(GAP) + s.px(2) + s.hair()) as i32
}

/// The ring's outer box on screen for an element at `b` in page device
/// pixels, with the page scrolled `scroll` device pixels down.
pub fn ring_box(b: [i32; 4], scroll: i32) -> [i32; 4] {
    let ([x, y, w, h], pad) = (b, ring_pad());
    [x - pad, y - scroll - pad, w + 2 * pad, h + 2 * pad]
}

/// The bars of a frame `t` thick just inside `r`, each clipped to a page
/// area `w` by `h`, as (x, y, w, h); a bar wholly off it is left out.
pub fn frame_bars(r: [i32; 4], t: i32, w: u32, h: u32) -> Vec<[u32; 4]> {
    let [x, y, rw, rh] = r;
    let sides = [[x, y, rw, t], [x, y + rh - t, rw, t], [x, y, t, rh], [x + rw - t, y, t, rh]];
    let mut out = Vec::new();
    for [x, y, bw, bh] in sides {
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + bw).min(w as i32), (y + bh).min(h as i32));
        if x1 > x0 && y1 > y0 {
            out.push([x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32]);
        }
    }
    out
}
