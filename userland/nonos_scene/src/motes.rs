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

//! Messages between capsules as packets of light: each surge of IPC sends
//! motes from one lit window to another, arcing over the street, a bright
//! head with a fading trail, gone when they arrive.

use crate::colour::add;
use crate::math::sin;
use crate::windows::lit;
use crate::{Renderer, WINDOWS};

/// Seconds a mote takes between windows, and the most in flight.
const LIFE: f32 = 1.6;
const MOST: usize = 24;
const HEAD: [u8; 3] = [170, 255, 255];

pub struct Mote {
    from: (f32, f32),
    to: (f32, f32),
    age: f32,
}

impl Renderer {
    /// Let `n` motes go, age the rest by `dt`, and drop those arrived.
    pub(crate) fn step_motes(&mut self, n: u32, dt: f32) {
        self.motes.iter_mut().for_each(|m| m.age += dt);
        self.motes.retain(|m| m.age < LIFE);
        let lit: alloc::vec::Vec<(i16, i16)> = (0..self.rooms.len())
            .filter(|&i| lit(i as u8 + 1, &self.level[..WINDOWS]))
            .map(|i| self.rooms[i])
            .collect();
        for _ in 0..n {
            if lit.len() < 2 || self.motes.len() >= MOST {
                return;
            }
            let a = self.rng.next_u32() as usize % lit.len();
            let b = (a + 1 + self.rng.next_u32() as usize % (lit.len() - 1)) % lit.len();
            let f = |p: (i16, i16)| (p.0 as f32, p.1 as f32);
            self.motes.push(Mote { from: f(lit[a]), to: f(lit[b]), age: 0.0 });
        }
    }

    pub(crate) fn draw_motes(&mut self, cam: i64, g: i64) {
        let top = g + 6 - self.art.towers.h as i64;
        let c = &mut self.canvas;
        for m in &self.motes {
            for k in 0..6 {
                let p = ((m.age - k as f32 * 0.03) / LIFE).clamp(0.0, 1.0);
                let rise = 28.0 * sin(p * core::f32::consts::PI);
                let x = (m.from.0 + (m.to.0 - m.from.0) * p) as i64 - cam;
                let y = (m.from.1 + (m.to.1 - m.from.1) * p - rise) as i64 + top;
                if x >= 0 && y >= 0 && x < c.w as i64 && y < c.h as i64 {
                    let i = y as usize * c.w + x as usize;
                    c.px[i] = add(c.px[i], HEAD, 256 - k * 40);
                }
            }
        }
    }
}
