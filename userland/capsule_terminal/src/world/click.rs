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
//! The pointer on the street: a click sends the figure walking to where it
//! points, and on to use the place there if one is in reach, as E would on
//! arrival. A key held takes the figure back at once. A click while a page
//! or the panel of the signboard is open is left to them.

use nonos_app_skeleton::{InputEvent, InputKind};

use crate::world::World;

/// How near the figure must come to where it was sent, in pixels; a
/// figure that walked past it, on a slow frame, has come to it too.
const THERE: f32 = 2.5;

impl World {
    /// A press within the painted street sets a goal and requests repaint.
    /// Presses outside the scene leave the current goal alone.
    pub(in crate::world) fn click(&mut self, e: &InputEvent) -> bool {
        if e.kind != InputKind::ButtonDown || self.overlaid() {
            return false;
        }
        let (Ok(x), Ok(y)) = (usize::try_from(e.x), usize::try_from(e.y)) else {
            return false;
        };
        let (width, height) = self.dmg.cell;
        let (Some(col), Some(row)) =
            (x.checked_div(width as usize), y.checked_div(height as usize))
        else {
            return false;
        };
        let Some(scene) = self.scene.as_ref() else { return false };
        if col >= scene.cols || row >= scene.rows {
            return false;
        }
        let (x, spot) = scene.pointed(col);
        clicked(x, spot);
        self.held.goal = Some((x, spot, x > scene.figure_at().0));
        true
    }

    /// Each frame: a key held drops the goal; the figure come to it stops
    /// there and uses the place it was sent to, if any.
    pub(in crate::world) fn follow_goal(&mut self) {
        if self.held.bits != 0 {
            self.held.goal = None;
        }
        let (Some((x, spot, east)), Some(scene)) = (self.held.goal, self.scene.as_ref()) else {
            return;
        };
        let ahead = if east { x - scene.figure_at().0 } else { scene.figure_at().0 - x };
        if ahead > THERE {
            return;
        }
        self.held.goal = None;
        if let Some(s) = spot {
            self.use_spot(s);
        }
    }
}

/// A line on the debug log for each click on the street: where it sent the
/// figure, and the place to use there.
fn clicked(x: f32, spot: Option<nonos_scene::Spot>) {
    let line = alloc::format!("[WORLD] clicked: to x {x:.1}, for {spot:?}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}
