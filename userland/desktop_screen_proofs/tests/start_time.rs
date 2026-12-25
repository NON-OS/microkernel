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

//! How long the desktop takes from the shell's start to its first frame on
//! the host, as tools/app-start/run.sh times each app: the shell's two
//! surfaces made, its context built as the shell builds it (fonts, theme,
//! bar, desktop), and the chrome painted whole once, at 1920x1080 as the
//! apps are timed. The first run is the cold start; the other 14 give the
//! warm median. The wallpaper is its own capsule and the compositor's copy
//! to the screen is not the shell's, so neither is in it.

use demo_screen_proofs::desk::paint_seen;
use std::time::Instant;

const RUNS: usize = 15;
const SIZE: (u32, u32) = (1920, 1080);

#[test]
#[ignore = "a timing, run by tools/app-start/run.sh"]
fn start_time() {
    let mut runs = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let t = Instant::now();
        let (desk, _) = paint_seen(SIZE.0, SIZE.1, |_| {}, |_| ());
        runs.push(t.elapsed().as_micros());
        drop(desk);
    }
    let cold = runs[0];
    let mut warm = runs[1..].to_vec();
    warm.sort_unstable();
    println!("START cold_us={} warm_us={} size={}x{}", cold, warm[warm.len() / 2], SIZE.0, SIZE.1);
}
