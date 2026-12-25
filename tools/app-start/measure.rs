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

// The body of each app's start-time test, mounted with include! after the
// test names its app type as `A`. A start is `A::new()` and the first
// paint at the size the manifest asks for: the host side of spawn to first
// frame. The first run is the cold start; the rest give a warm median.

use nonos_app_skeleton::runner::chrome::learn_display;
use nonos_app_skeleton::{App, PaintBuffer};
use std::time::Instant;

const RUNS: usize = 15;

#[test]
#[ignore = "a timing, run by tools/app-start/run.sh"]
fn start_time() {
    learn_display(1920, 1080);
    let mut runs = Vec::with_capacity(RUNS);
    let mut size = (0, 0);
    for _ in 0..RUNS {
        let t = Instant::now();
        let mut a = A::new();
        let m = a.manifest();
        let (w, h) = (m.width.max(1), m.height.max(1));
        let mut px = vec![0u32; (w * h) as usize];
        a.paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
        runs.push(t.elapsed().as_micros());
        size = (w, h);
    }
    let cold = runs[0];
    let mut warm = runs[1..].to_vec();
    warm.sort_unstable();
    println!("START cold_us={} warm_us={} size={}x{}", cold, warm[warm.len() / 2], size.0, size.1);
}
