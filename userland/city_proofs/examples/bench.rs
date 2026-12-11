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
//! The cost of the renderer at the 16-agent fixture: the city replayed whole,
//! then FRAMES frames drawn at 1280x720 with the clock advancing a 60 Hz
//! frame each time, so scaffolds, workers, smoke and sparks all move.
//! Prints the mean, the 99th percentile and the worst frame, and the
//! frames per second the mean allows. Run with --release.

use std::time::Instant;

use city_proofs::{replay, TERMINAL16};
use nonos_city::{render, Frame};

const FRAMES: usize = 600;
const STEP_MS: u64 = 16;

fn main() {
    let (w, h) = std::env::args()
        .nth(1)
        .and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().ok(), b.parse().ok())))
        .and_then(|p| Some((p.0?, p.1?)))
        .unwrap_or((1280u32, 720u32));
    let city = replay(TERMINAL16);
    let mut px = vec![0u32; (w * h) as usize];
    let mut times = Vec::with_capacity(FRAMES);
    for i in 0..FRAMES {
        let now = city.t_ms.saturating_sub(4000) + i as u64 * STEP_MS;
        let start = Instant::now();
        let mut f = Frame::new(&mut px, w as usize, w, h).expect("a frame that fits");
        render(&city, now, &mut f);
        times.push(start.elapsed().as_micros() as u64);
    }
    let mean = times.iter().sum::<u64>() / FRAMES as u64;
    times.sort_unstable();
    let p99 = times[FRAMES * 99 / 100];
    let worst = times[FRAMES - 1];
    println!(
        "city {w}x{h}: {} agents, {} buildings, {FRAMES} frames: mean {:.2} ms, p99 {:.2} ms, worst {:.2} ms, {:.0} fps at the mean",
        city.agents.len(),
        city.buildings.len(),
        mean as f64 / 1000.0,
        p99 as f64 / 1000.0,
        worst as f64 / 1000.0,
        1_000_000.0 / mean.max(1) as f64
    );
}
