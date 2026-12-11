// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Frame time on this machine: p50 and p99 over a run of frames at 1080p
//! and 4K, one core, printed for the record. Run on demand:
//! cargo test --release --test frame_time -- --ignored --nocapture

use std::time::Instant;

use nonos_boot_scene::bake::bake;
use nonos_boot_scene::frame::frame;
use nonos_boot_scene::{Atlas, Beat, Moment};

/// The bake once, then p50 and p99 of `frames` frames, in ms.
fn run(w: u32, h: u32, frames: u32) -> (f64, f64, f64) {
    let t = Instant::now();
    let (baked, atlas) = (bake(w, h), Atlas::build());
    let once = t.elapsed().as_secs_f64() * 1000.0;
    let mut px = vec![0u32; (w * h) as usize];
    let mut ms: Vec<f64> = (0..frames)
        .map(|i| {
            let m = Moment {
                t_ms: 2000 + i * 16,
                beat: Beat::Measure,
                since_ms: i * 16,
                reduced: false,
                data: &[7; 32],
            };
            let t = Instant::now();
            frame(&baked, &atlas, &mut px, w as usize, &m);
            t.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    ms.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f64| ms[((ms.len() - 1) as f64 * q).round() as usize];
    (once, at(0.5), at(0.99))
}

#[test]
#[ignore]
fn frame_time() {
    for (w, h, n) in [(1920, 1080, 20), (3840, 2160, 8)] {
        let (once, p50, p99) = run(w, h, n);
        println!("{w}x{h}: bake {once:.0} ms once, frame p50 {p50:.1} ms, p99 {p99:.1} ms");
    }
}
