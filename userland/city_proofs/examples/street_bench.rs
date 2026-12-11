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
//! The cost of the street view at the 16-agent fixture: the owner walks from the
//! the crossing of town hall for FRAMES frames of 60 Hz, a stride and a slight
//! turn each frame, while the clock moves the agents along their routes,
//! and each frame is drawn through the street renderer with its depth
//! buffer. Prints the mean, the 99th percentile and the worst frame, and
//! the frames per second the mean allows. Run with --release.

use std::time::Instant;

use city_proofs::{replay, TERMINAL16};
use nonos_city::street::render_street;
use nonos_city::street::stride::{start, step};
use nonos_city::Frame;

const FRAMES: usize = 600;
const STEP_MS: u64 = 16;
/// A 60 Hz frame of walking at the pace of the feet, and a slow turn.
const STRIDE: i64 = 26;
const TURN: i32 = 2;

fn main() {
    let (w, h) = std::env::args()
        .nth(1)
        .and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().ok(), b.parse().ok())))
        .and_then(|p| Some((p.0?, p.1?)))
        .unwrap_or((1280u32, 720u32));
    let city = replay(TERMINAL16);
    let mut px = vec![0u32; (w * h) as usize];
    let mut depth = vec![0u32; px.len()];
    let mut times = Vec::with_capacity(FRAMES);
    let mut owner = start();
    for i in 0..FRAMES {
        let now = city.t_ms.saturating_sub(4000) + i as u64 * STEP_MS;
        owner = step(&city, owner, STRIDE, TURN);
        let begun = Instant::now();
        let mut f = Frame::new(&mut px, w as usize, w, h).expect("a frame that fits");
        render_street(&city, now, &owner, &mut f, &mut depth);
        times.push(begun.elapsed().as_micros() as u64);
    }
    let n = times.len();
    let mean = times.iter().sum::<u64>() / n as u64;
    times.sort_unstable();
    let (p99, worst) = (times[n * 99 / 100], times[n - 1]);
    println!(
        "street {w}x{h}: {} agents, {} buildings, {n} frames walking: mean {:.2} ms, p99 {:.2} ms, worst {:.2} ms, {:.0} fps at the mean",
        city.agents.len(),
        city.buildings.len(),
        mean as f64 / 1000.0,
        p99 as f64 / 1000.0,
        worst as f64 / 1000.0,
        1_000_000.0 / mean.max(1) as f64
    );
}
