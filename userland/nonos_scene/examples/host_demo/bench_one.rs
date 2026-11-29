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

use std::time::Instant;

use nonos_scene::encode::{Depth, Encoder};
use nonos_scene::{Inputs, Renderer};

use super::args::depth_name;

pub const FRAMES: usize = 120;

fn scripted(f: usize) -> Inputs {
    let mut inp = Inputs::default();
    let on = (f as f32 / 30.0).min(6.0);
    for (i, w) in inp.windows.iter_mut().enumerate() {
        *w = (on - i as f32).clamp(0.0, 1.0);
    }
    inp.lamps = [1.0, 0.6];
    inp.release = if f.is_multiple_of(10) { 2 } else { 0 };
    inp
}

pub fn one(c: usize, rows: usize, d: Depth) {
    let t0 = Instant::now();
    let mut r = Renderer::new(c, rows);
    let build = t0.elapsed().as_secs_f64() * 1e3;
    let (mut enc, mut out) = (Encoder::new(d), Vec::new());
    let (mut full, mut sum, mut most, mut ms) = (0, 0, 0, 0.0);
    for f in 0..FRAMES {
        let t = Instant::now();
        out.clear();
        enc.frame(r.frame(&scripted(f), 1.0 / 15.0), c, 0, &mut out);
        ms += t.elapsed().as_secs_f64() * 1e3;
        if f == 0 {
            full = out.len();
        } else {
            (sum, most) = (sum + out.len(), most.max(out.len()));
        }
    }
    // Then hold every input still: what does a settled scene cost?
    let held = Inputs {
        windows: [1.0; 6],
        lamps: [1.0, 0.6],
        cpu: 0.5,
        jobs: 2,
        apps: 3,
        ..Inputs::default()
    };
    for _ in 0..60 {
        out.clear();
        enc.frame(r.frame(&held, 1.0 / 15.0), c, 0, &mut out);
    }
    let mean = sum / (FRAMES - 1);
    let size = format!("{c}x{rows}");
    let per = ms / FRAMES as f64;
    println!(
        "{size:>9} {:>11} {build:>9.1} {per:>9.2} {full:>8} {mean:>8} {most:>8} {:>8}",
        depth_name(d),
        out.len()
    );
}
