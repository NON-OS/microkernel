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

//! Each pass looks at every window (watch.rs): an undrawn one is stamped
//! with the time it was first seen so, and one whose notes changed is
//! repainted whole, so its frame shows them, or no longer does, at once.

use super::super::damage::Rect;
use super::table::SceneTable;
use super::watch::Watch;

impl SceneTable {
    /// Look at every window on a `canvas` at `now` (uptime ms, never 0 once
    /// the loop runs); `flooding` says who sends damage too fast. Each place
    /// to repaint goes to `repaint`.
    pub fn look(
        &mut self,
        canvas: (u32, u32),
        now: i64,
        flooding: impl Fn(u32) -> bool,
        mut repaint: impl FnMut(Rect),
    ) {
        let now = now.max(1);
        for l in self.entries.iter_mut().filter(|l| l.in_use && l.keyed && l.window_id != 0) {
            if !l.watch.drawn && l.watch.since == 0 {
                l.watch.since = now;
            }
            let notes = l.watch.due(canvas, now, flooding(l.owner_pid));
            if notes != l.watch.notes {
                l.watch = Watch { notes, ..l.watch };
                repaint(Rect { x: l.x, y: l.y, width: l.width, height: l.height });
            }
        }
    }
}
