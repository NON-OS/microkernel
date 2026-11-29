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

use nonos_app_skeleton::PaintBuffer;

use super::door::DOOR_MS;
use super::World;

const INK: u32 = 0xff0a_0b0d;
/// The brand's cyan, #66FFFF, edging the door.
const CYAN: u32 = 0xff66_ffff;

impl World {
    /// The door's frame over the world, `adv` by `lh` pixels a cell.
    pub(super) fn paint_door(&self, fb: &mut PaintBuffer, adv: u32, lh: u32, now_ms: i64) {
        let Some(d) = self.door.as_ref() else { return };
        let t = ((now_ms - d.start_ms) as f32 / DOOR_MS as f32).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - t) * (1.0 - t);
        let f = if d.entering { e } else { 1.0 - e };
        // The console's cell on the street as drawn now, so a first step out
        // of a window that opened in the shell grows from it too.
        let from = self.scene.as_ref().map_or((0, 0), |s| s.console_cell());
        let (cx, cy) = ((from.0 as u32 * adv) as f32, (from.1 as u32 * lh) as f32);
        let lerp = |a: f32, b: f32| (a + (b - a) * f) as u32;
        let (x0, y0) = (lerp(cx, 0.0), lerp(cy, 0.0));
        let (x1, y1) =
            (lerp(cx + adv as f32, fb.width as f32), lerp(cy + lh as f32, fb.height as f32));
        let (w, h) = (x1.saturating_sub(x0).max(2), y1.saturating_sub(y0).max(2));
        fb.fill_rect(x0, y0, w, h, INK);
        for (x, y, rw, rh) in [
            (x0, y0, w, 2),
            (x0, y1.saturating_sub(2), w, 2),
            (x0, y0, 2, h),
            (x1.saturating_sub(2), y0, 2, h),
        ] {
            fb.fill_rect(x, y, rw, rh, CYAN);
        }
    }
}
