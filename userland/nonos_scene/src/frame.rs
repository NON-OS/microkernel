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

use crate::math::{clamp01, settle};
use crate::street::{camera, ground};
use crate::{Cell, Inputs, Renderer, LAMPS, WINDOWS};

/// How quickly a light moves toward its level, a second; then it holds.
const SETTLE: f32 = 3.0;
/// The signboard's frames a second with the processors fully busy.
const NEON_RATE: f32 = 8.0;

impl Renderer {
    /// Advance by `dt` seconds toward `input` and draw the frame: the still
    /// backdrop (drawn again only when the camera or a window changed),
    /// then what moves over it, near to far last.
    pub fn frame(&mut self, input: &Inputs, dt: f32) -> &[Cell] {
        let dt = if dt.is_finite() { dt.clamp(0.0, 1.0) } else { 0.0 };
        self.t += dt;
        let k = clamp01(dt * SETTLE);
        for i in 0..WINDOWS + LAMPS {
            let target = if i < WINDOWS { input.windows[i] } else { input.lamps[i - WINDOWS] };
            self.level[i] = settle(self.level[i], clamp01(target), k);
        }
        if input.release > 0 {
            self.face = (self.face + 1) % 4;
        }
        let cpu = clamp01(input.cpu);
        self.neon = (self.neon + dt * NEON_RATE * cpu) % 4.0;
        self.step_motes(input.release, dt);
        self.step_dust(dt);
        let (cam, g) = (camera(self.hero.x, self.cols), ground(self.rows * 2));
        self.backdrop(cam, g);
        self.canvas.px.copy_from_slice(&self.back.px);
        self.draw_motes(cam, g);
        self.draw_lamps(cam, g);
        self.draw_props(cam, g);
        self.draw_beacon(input.net, cam, g);
        self.draw_work(input.jobs, input.apps, cam, g);
        self.draw_steam(cpu, cam, g);
        self.draw_hero(cam, g);
        self.draw_dust(cam, g);
        self.draw_hint(cam, g);
        let w = self.cols;
        for (i, cell) in self.cells.iter_mut().enumerate() {
            let (c, r) = (i % w, i / w);
            let px = [self.canvas.px[2 * r * w + c], self.canvas.px[(2 * r + 1) * w + c]];
            *cell = Cell { ch: b' ', rgb: [0; 3], bold: false, px };
        }
        &self.cells
    }
}
