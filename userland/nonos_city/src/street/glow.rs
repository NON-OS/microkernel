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
//! Light in the street: a glow at a world point, sized by its distance,
//! lighting only what stands behind it.

use super::camera::{Camera, NEAR};
use super::target::{Target, IZ_ONE};
use super::trig::V3;

/// A glow `r` world units wide at `at`, `alpha` of 256 at its middle.
pub fn project_glow(t: &mut Target, cam: &Camera, at: V3, r: i64, c: u32, alpha: u32) {
    let v = cam.view(at);
    if v.z < NEAR {
        return;
    }
    let (sx, sy, z) = cam.project(v);
    let (cx, cy) = ((sx >> 4) as i32, (sy >> 4) as i32);
    let rp = (r * cam.focal / z).clamp(1, 400) as i32;
    if cx + rp < 0 || cy + rp < 0 || cx - rp >= t.width() || cy - rp >= t.height() {
        return;
    }
    let iz = IZ_ONE / z;
    let rr = (rp * rp) as i64;
    for dy in -rp..=rp {
        for dx in -rp..=rp {
            let d = (dx * dx + dy * dy) as i64;
            if d < rr {
                let fall = ((rr - d) * 256 / rr) as u32;
                t.glow_at(cx + dx, cy + dy, iz, c, alpha * fall * fall / 65536);
            }
        }
    }
}
