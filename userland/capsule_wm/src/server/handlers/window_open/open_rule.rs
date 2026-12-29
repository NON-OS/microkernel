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

//! Where a window that asks for a set place opens: on a free half of the
//! screen. The right half first, so the first window, the Terminal at
//! start, stands on the right; the next takes the left. A half is taken
//! while a showing window covers its middle. With every half taken the
//! window opens centred at its own size (cascade.rs, first slot).
//!
//! Each display is tried in turn, the first first: `works` holds the work
//! area of each, between its menubar and its foot.

use super::halves::{half, Area, Half};

/// The rect a window opens at, or None when every half of every display in
/// `works` is taken by one of the `showing` window rects.
pub fn free_half(works: &[Area], quarters: u32, showing: &[Area]) -> Option<Area> {
    for &work in works {
        for side in [Half::Right, Half::Left] {
            let r = half(side, work, quarters);
            if !showing.iter().any(|&s| covers(s, middle(r))) {
                return Some(r);
            }
        }
    }
    None
}

fn middle((x, y, w, h): Area) -> (u32, u32) {
    (x + w / 2, y + h / 2)
}

fn covers((x, y, w, h): Area, (px, py): (u32, u32)) -> bool {
    px >= x && py >= y && px - x < w && py - y < h
}
