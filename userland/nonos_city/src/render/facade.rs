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
//! What a wall shows: a grid of windows, a pane decided once per window
//! and floor, lit ones spilling a little light above and below.

use super::frame::Frame;

/// Pixels between window columns on a wall.
pub const WINDOW_PITCH: i32 = 4;

/// A window pane: its colour, and whether it is lit and glows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pane {
    pub c: u32,
    pub lit: bool,
}

/// What a wall shows at a window: `col` counts windows from the wall
/// near corner, `floor` from the roof down. None draws plain wall.
pub trait Facade {
    /// Pixels per floor; under 3 the walls are drawn without windows.
    fn floor_px(&self) -> i32;
    fn window(&self, right: bool, col: i32, floor: i32) -> Option<Pane>;
}

pub struct Blank;

impl Facade for Blank {
    fn floor_px(&self) -> i32 {
        0
    }

    fn window(&self, _: bool, _: i32, _: i32) -> Option<Pane> {
        None
    }
}

pub fn windows(
    f: &mut Frame,
    facade: &impl Facade,
    (x, right, col): (i32, bool, i32),
    top: i32,
    end: i32,
    fp: i32,
) {
    let mut floor = 0;
    let mut y0 = top + 1;
    while y0 < end {
        let y1 = (y0 + fp - 2).min(end);
        if let Some(pane) = facade.window(right, col, floor) {
            f.vspan(x, y0, y1, pane.c);
            if pane.lit {
                f.add_px(x, y0 - 1, pane.c, 40);
                f.add_px(x, y1, pane.c, 40);
            }
        }
        floor += 1;
        y0 += fp;
    }
}
