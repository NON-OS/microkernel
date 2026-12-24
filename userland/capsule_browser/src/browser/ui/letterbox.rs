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

//! The box a web page is drawn in: the window's page area cut down to whole
//! steps of 200 by 100 CSS px, as Tor Browser letterboxes its windows,
//! centred across and set at the top. Its layout, media queries, scrolling
//! and scripts all see that box, so the size a page reads moves only in
//! those steps and not with every pixel of the window, the sidebar or the
//! display scale. A page area smaller than one step is given as it is.

use super::rect::Rect;
use crate::browser::layout::boxmodel::to_css;

/// The width a web page is given moves in steps of this many CSS px.
pub const STEP_W: u32 = 200;
/// The height a web page is given moves in steps of this many CSS px.
pub const STEP_H: u32 = 100;

/// `css` px down to a whole number of `step`s; under one step, as it is.
pub fn step(css: u32, step: u32) -> u32 {
    match css < step {
        true => css,
        false => css - css % step,
    }
}

/// The box inside `area`, in device px at `q` quarters, that a web page is
/// drawn in: the fewest device px that hold its stepped CSS size, never
/// more than `area` has.
pub fn letterbox(area: Rect, q: u32) -> Rect {
    let fit = |dev: i32, by: u32| {
        let css = step(to_css(dev.max(0), q).max(0) as u32, by);
        let need = (css as i64 * q.max(1) as i64 + 3) / 4;
        need.min(dev.max(0) as i64) as i32
    };
    let (w, h) = (fit(area.w, STEP_W), fit(area.h, STEP_H));
    Rect::new(area.x + (area.w - w) / 2, area.y, w, h)
}
