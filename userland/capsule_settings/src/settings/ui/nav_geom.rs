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

//! Where each sidebar entry is drawn and clicked. An entry is `nav_h` tall
//! with `nav_gap` after it, unless the window is too short to hold every
//! entry that tall: then each entry gives up its air, never its line, so
//! the last one still ends inside the window at the largest text.

use nonos_toolkit::font::ttf::line_height;

use crate::settings::section::{Section, SECTIONS};

use super::metrics::metrics;

/// How tall each entry is and the gap after it, in a window `win_h` tall.
/// Squeezed, the entries share the height below `nav_top` evenly, and are
/// never shorter than one line of their label.
pub fn pitch(win_h: u32) -> (u32, u32) {
    let m = metrics();
    let (n, gap) = (SECTIONS.len() as u32, m.nav_gap);
    let room = win_h.saturating_sub(m.nav_top) + gap;
    if n * (m.nav_h + gap) <= room {
        return (m.nav_h, gap);
    }
    let line = line_height(m.body_px).max(0) as u32;
    ((room / n).saturating_sub(gap).max(line), gap)
}

pub fn row_y(index: usize, win_h: u32) -> u32 {
    let (h, gap) = pitch(win_h);
    metrics().nav_top + index as u32 * (h + gap)
}

pub fn row_x() -> u32 {
    metrics().nav_pad_x / 2
}

pub fn row_w() -> u32 {
    let m = metrics();
    m.sidebar_w - m.nav_pad_x
}

/// Which nav entry covers `y`, in sidebar-local coordinates, in a window
/// `win_h` tall. The painter walks the same `row_y`, so a click cannot land
/// on a different entry than the one drawn under the pointer.
pub fn at(x: i32, y: i32, win_h: u32) -> Option<Section> {
    let (m, (h, gap)) = (metrics(), pitch(win_h));
    if x < 0 || x >= m.sidebar_w as i32 || y < m.nav_top as i32 {
        return None;
    }
    let offset = (y - m.nav_top as i32) as u32;
    let index = (offset / (h + gap)) as usize;
    if offset % (h + gap) >= h {
        return None;
    }
    SECTIONS.get(index).copied()
}
