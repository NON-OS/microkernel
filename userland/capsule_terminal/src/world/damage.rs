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

//! Painting only what changed. A frame in which the figure walks changes
//! the cells around it and the reach of its lantern, not the whole window,
//! so the world tells the window runner the box of cells that differ from
//! what the buffer holds and paints that box alone. Anything drawn over
//! the world (a panel, the walkthrough, the door) and a buffer the runner
//! says is stale (`whole`) take the whole window again.

use nonos_scene::Cell;

use super::World;
use crate::layout::Rect;

#[derive(Default)]
pub struct Damage {
    /// The cells that differ from the buffer: x0, y0, x1, y1, exclusive.
    cells: Option<(usize, usize, usize, usize)>,
    /// The next paint must draw everything.
    pub whole: bool,
    /// A cell's size in pixels, as last painted.
    pub cell: (u32, u32),
    /// The box the next paint was promised to draw alone.
    pub promised: Option<(usize, usize, usize, usize)>,
}

impl Damage {
    /// Note the move from `was` to `now`, grids `cols` wide.
    pub fn diff(&mut self, was: &[Cell], now: &[Cell], cols: usize) {
        if was.len() != now.len() || cols == 0 {
            self.whole = true;
            return;
        }
        let changed = was.iter().zip(now).enumerate().filter(|(_, (a, b))| a != b);
        for (i, _) in changed {
            let (x, y) = (i % cols, i / cols);
            let b = self.cells.get_or_insert((x, y, x + 1, y + 1));
            *b = (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1));
        }
    }
}

impl World {
    /// The rect the next paint will draw alone, in pixels, or None to draw
    /// the whole window.
    pub fn take_damage(&mut self) -> Option<Rect> {
        let d = &mut self.dmg;
        let overlays = self.panel.open || self.book.open || self.shop.open;
        let others = overlays || self.door.is_some() || self.guide.shown();
        let cells = d.cells.take();
        d.promised = cells.filter(|_| !(others || core::mem::take(&mut d.whole) || d.cell.0 == 0));
        let (x0, y0, x1, y1) = d.promised?;
        let (w, h) = d.cell;
        Some(Rect {
            x: x0 as u32 * w,
            y: y0 as u32 * h,
            w: (x1 - x0) as u32 * w,
            h: (y1 - y0) as u32 * h,
        })
    }
}
