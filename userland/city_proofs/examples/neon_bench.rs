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
//! for FRAMES frames of 60 Hz as the City draws its ASCII and its neon look,
//! through every pass (buffers, lamps, wet streets, bloom, light, focus) and
//! the present onto a 1920x1080 and a 3840x2160 screen. Prints the mean, the
//! 99th percentile and the frames per second the mean allows. Run with
//! --release.

use std::time::Instant;

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use nonos_city::City;
use nonos_eventlog::{Edit, Event};

const FRAMES: usize = 240;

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

/// The neon look as the City draws it (capsule_city city/looks.rs): a
/// picture of the screen over `k`, at most 540 rows, round the city
/// first block, at the first distance of the neon look (`out` 1) or one step
/// nearer set in type (the ASCII look), then presented `k` times over onto
/// the screen. The first FRAMES frames warm the kept towers; the next
/// FRAMES are measured.
fn run(city: &City, (sw, sh): (usize, usize), ascii: bool) {
    let k = sh.div_ceil(540).max(2);
    let (w, h) = (sw / k, sh / k);
    let mut n = Neon::new();
    let mut screen = vec![0u32; sw * sh];
    let off = ((sw - w * k) / 2, (sh - h * k) / 2);
    let mut times = Vec::with_capacity(FRAMES);
    for i in 0..2 * FRAMES {
        let now = city.t_ms + 60_000 + i as u64 * 16;
        let begun = Instant::now();
        n.render(city, now, (TILE * 4, TILE * 4), if ascii { 0 } else { 1 }, w, h);
        if ascii {
            n.present_ascii(&mut screen, sw, (sw, sh), off, k);
        } else {
            n.present(&mut screen, sw, (sw, sh), off, k);
        }
        if i >= FRAMES {
            times.push(begun.elapsed().as_micros() as u64);
        }
    }
    times.sort_unstable();
    let mean = times.iter().sum::<u64>() / FRAMES as u64;
    let p99 = times[FRAMES * 99 / 100];
    println!(
        "{} screen {sw}x{sh}, picture {w}x{h} at {k}x, {} agents: mean {:.2} ms, p99 {:.2} ms, {:.0} fps at the mean",
        if ascii { "ascii" } else { "neon" },
        city.agents.len(),
        mean as f64 / 1000.0,
        p99 as f64 / 1000.0,
        1_000_000.0 / mean.max(1) as f64
    );
}

fn main() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let many = crowded(city.clone());
    for screen in [(1920, 1080), (3840, 2160)] {
        for ascii in [true, false] {
            run(&city, screen, ascii);
            run(&many, screen, ascii);
        }
    }
}
