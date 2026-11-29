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

//! The console's box vents steam as the processors work: as many of its
//! six puffs rise as the processors are busy, a sixth each, denser the
//! busier, and an idle machine's vent is still.

use crate::colour::mix;
use crate::math::sin;
use crate::spot::{place, Spot};
use crate::Renderer;

const PUFFS: usize = 6;
/// Seconds for a puff to rise and go, and how high it goes in pixels.
const LIFE: f32 = 4.0;
const RISE: f32 = 44.0;
const STEAM: [u8; 3] = [150, 176, 186];

impl Renderer {
    pub(crate) fn draw_steam(&mut self, cpu: f32, cam: i64, g: i64) {
        let cpu = cpu.clamp(0.0, 1.0);
        let puffs = (cpu * PUFFS as f32 + 0.5) as usize;
        let vent = (place(Spot::Console) + 22.0 - cam as f32, (g - 31) as f32);
        let c = &mut self.canvas;
        for i in 0..puffs {
            let p = (self.t / LIFE + i as f32 / PUFFS as f32) % 1.0;
            let cx = vent.0 + 6.0 * p + 2.0 * sin(self.t * 0.9 + i as f32 * 1.7);
            let cy = vent.1 - RISE * p;
            let r = 1.0 + 4.0 * p;
            let thick = (0.3 + 0.5 * cpu) * (1.0 - p);
            let ri = r as i64 + 1;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let d = (dx * dx + dy * dy) as f32 / (r * r);
                    let (x, y) = (cx as i64 + dx, cy as i64 + dy);
                    // A thin puff is a scatter of dots, a thick one solid.
                    let solid = thick * (1.0 - d) > ((x + 2 * y).rem_euclid(4) as f32 + 0.5) / 4.0;
                    if d < 1.0 && solid && x >= 0 && y >= 0 && x < c.w as i64 && y < c.h as i64 {
                        let i = y as usize * c.w + x as usize;
                        c.px[i] = mix(c.px[i], STEAM, 150);
                    }
                }
            }
        }
    }
}
