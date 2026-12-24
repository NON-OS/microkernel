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
//! The cost of the neon city: the 16-agent fixture, and the same with 48 more
//! The neon look's renderer alone, frame after frame, on the recorded city
//! and on the same city with agents sent to its files (as neon_bench.rs):
//! the towers laid from their kept sprites and the relight, its bloom
//! remade only where the picture changed, timed without the present. Prints the median and the lower quartile of the
//! measured frames, which a busy machine moves less than the mean. Run with
//! --release, best on one core (taskset -c N), before and after a change.

use std::time::Instant;

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use nonos_city::City;
use nonos_eventlog::{Edit, Event};

/// Frames measured; the first argument changes it (a short run under an
/// instruction counter: valgrind --tool=callgrind).
const FRAMES: usize = 400;
/// Frames drawn first, unmeasured: a sprite is made for at most four
/// finished towers a frame (tower_kept.rs), so the recorded city's 868 are
/// all kept only after some 220 frames. The second argument changes it.
const WARM: usize = 300;

fn crowded(mut city: City) -> City {
    let n = city.buildings.len();
    let t = city.t_ms;
    for k in 16..64u16 {
        let path = city.buildings[(k as usize * 13) % n].path.clone();
        let edit =
            Edit { task: 900 + k as u32, agent: k, added: 1, removed: 0, size: 9, path: &path };
        city.apply_event(t, &Event::Edit(edit));
    }
    city
}

fn run(city: &City, name: &str, (warm, frames): (usize, usize)) {
    let (w, h) = (960, 540);
    let mut n = Neon::new();
    let mut times = Vec::with_capacity(frames);
    for i in 0..warm + frames {
        let now = city.t_ms + 60_000 + i as u64 * 16;
        let begun = Instant::now();
        n.render(city, now, (TILE * 4, TILE * 4), 1, w, h);
        if i >= warm {
            times.push(begun.elapsed().as_micros() as u64);
        }
    }
    times.sort_unstable();
    let ms = |us: u64| us as f64 / 1000.0;
    println!(
        "render {name} {w}x{h}: median {:.2} ms, lower quartile {:.2} ms",
        ms(times[frames / 2]),
        ms(times[frames / 4])
    );
}

fn main() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let many = crowded(city.clone());
    let frames = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(FRAMES).max(1);
    let warm = std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(WARM);
    run(&city, "16 agents", (warm, frames));
    run(&many, "64 agents", (warm, frames));
}
