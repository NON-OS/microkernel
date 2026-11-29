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

//! scripted input (printed with the results), so runs compare.

use nonos_scene::encode::Depth;

use super::bench_one::{one, FRAMES};

pub fn bench() {
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    println!("nonos_scene bench, host-side ({cpus} logical CPUs on this host)");
    println!("input: windows step on over 2 s, 2 particles every 10th frame, {FRAMES} frames");
    println!("at dt = 1/15 s; then 60 frames with every input held (settled B: the last)");
    println!(
        "{:>9} {:>11} {:>9} {:>9} {:>8} {:>8} {:>8} {:>8}",
        "size", "depth", "build ms", "frame ms", "full B", "mean B", "max B", "settled"
    );
    for (c, rows) in [(80, 23), (160, 47), (200, 59)] {
        for d in [Depth::True, Depth::Ansi256, Depth::Mono] {
            one(c, rows, d);
        }
    }
}
