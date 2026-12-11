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
//! agents sent to its files by edit records (a load fixture), each drawn
//! for FRAMES frames of 60 Hz over its busiest district, through every
//! pass (buffers, lamps, wet streets, bloom, light), at the picture
//! sizes the capsule draws 1280x720 and 1920x1080 at. Prints the mean, the
//! 99th percentile and the frames per second the mean allows. Run with
//! --release.

use std::time::Instant;

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use nonos_city::world::layout::block_origin;
use nonos_city::City;
use nonos_eventlog::{Edit, Event};

const FRAMES: usize = 240;

fn busiest(city: &City) -> (i64, i64) {
    let d =
        (0..city.districts.len()).max_by_key(|&d| city.districts[d].buildings).expect("districts");
    let (bx, by) = block_origin(city.districts[d].block);
    (bx as i64 * TILE + TILE * 7 / 2, by as i64 * TILE + TILE * 7 / 2)
}

fn crowded(mut city: City) -> City {
    let n = city.buildings.len();
    let t = city.t_ms;
    for k in 16..64u16 {
        let path = city.buildings[(k as usize * 13) % n].path.clone();
        city.apply_event(
            t,
            &Event::Edit(Edit {
                task: 900 + k as u32,
                agent: k,
                added: 1,
                removed: 0,
                size: 9,
                path: &path,
            }),
        );
    }
    city
}

fn run(name: &str, city: &City, (w, h): (usize, usize)) {
    let mut n = Neon::new();
    let centre = busiest(city);
    let mut times = Vec::with_capacity(FRAMES);
    for i in 0..FRAMES {
        let now = city.t_ms + 60_000 + i as u64 * 16;
        let begun = Instant::now();
        n.render(city, now, centre, 0, w, h);
        times.push(begun.elapsed().as_micros() as u64);
    }
    times.sort_unstable();
    let mean = times.iter().sum::<u64>() / FRAMES as u64;
    let p99 = times[FRAMES * 99 / 100];
    println!(
        "neon {name}, {} agents, picture {w}x{h}: mean {:.2} ms, p99 {:.2} ms, {:.0} fps at the mean",
        city.agents.len(),
        mean as f64 / 1000.0,
        p99 as f64 / 1000.0,
        1_000_000.0 / mean.max(1) as f64
    );
}

fn main() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let many = crowded(city.clone());
    for (label, size) in [("1280x720 at 3x", (426, 240)), ("1920x1080 at 3x", (640, 360))] {
        run(label, &city, size);
        run(label, &many, size);
    }
}
