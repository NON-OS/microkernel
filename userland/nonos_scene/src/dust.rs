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

//! The shinobi's footwork: a puff of dust at the feet as it sets off or
//! turns (kicked back from the way it runs) or stops (skidding on ahead),
//! gone in under half a second.

use crate::Renderer;

/// Seconds a puff lasts, and the most at once.
const LIFE: f32 = 0.45;
const MOST: usize = 6;
/// The dust, lit by the street.
const DUST: [u8; 3] = [246, 236, 255];
/// Each grain's reach along the street, and its rise, in pixels.
const GRAINS: [(f32, f32); 6] =
    [(3.0, 2.0), (6.0, 5.0), (9.0, 3.0), (12.0, 6.0), (15.0, 2.0), (8.0, 1.0)];

/// A puff: where, the way its grains fly (-1 west, 1 east), and its age.
pub struct Puff {
    x: f32,
    way: f32,
    age: f32,
}

impl Renderer {
    /// A puff where the figure stands, if setting off, turning or stopping
    /// is what its last step did (`was`: moving and facing west before).
    pub(crate) fn kick(&mut self, was: (bool, bool)) {
        let h = &self.hero;
        let (set_off, turned) = (h.moving && !was.0, h.moving && was.0 && h.left != was.1);
        let stopped = !h.moving && was.0;
        if !(set_off || turned || stopped) || self.dust.len() >= MOST {
            return;
        }
        let ahead = if h.left { -1.0 } else { 1.0 };
        let way = if stopped { ahead } else { -ahead };
        self.dust.push(Puff { x: h.x, way, age: 0.0 });
    }

    pub(crate) fn step_dust(&mut self, dt: f32) {
        self.dust.iter_mut().for_each(|p| p.age += dt);
        self.dust.retain(|p| p.age < LIFE);
    }

    pub(crate) fn draw_dust(&mut self, cam: i64, g: i64) {
        for p in &self.dust {
            let k = p.age / LIFE;
            let fade = ((1.0 - k * k) * 240.0) as u16;
            for (reach, rise) in GRAINS {
                let x = (p.x + p.way * reach * (0.4 + k)) as i64 - cam;
                let y = g - (rise * (1.0 - (2.0 * k - 1.0) * (2.0 * k - 1.0))) as i64;
                self.canvas.blend(x, y, DUST, fade);
                self.canvas.blend(x + 1, y, DUST, fade);
            }
        }
    }
}
