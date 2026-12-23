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

use nonos_toolkit::widgets::Rect;

use crate::about::section::{Section, SECTIONS};

use super::metrics::Frame;

/// The band of entry `index`: the whole width of the rail, so a press beside
/// a short word still lands on it.
pub fn rect(f: &Frame, index: usize) -> Rect {
    Rect { x: 0, y: f.nav_top + index as u32 * f.nav_h, w: f.rail_w, h: f.nav_h }
}

/// The entry under a point of the window, by the bands the painter uses.
pub fn at(f: &Frame, x: i32, y: i32) -> Option<Section> {
    if x < 0 || x >= f.rail_w as i32 || y < f.nav_top as i32 {
        return None;
    }
    let row = (y - f.nav_top as i32) as u32 / f.nav_h;
    SECTIONS.get(row as usize).copied()
}
