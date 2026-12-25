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

//! The bar's once-a-second cost, on the host, by the shell's own code: the
//! strip under the menu bar painted again as the clock tick paints it
//! (server/runner/refresh_clock.rs), with a battery discharging whose
//! charge falls a point every thirty ticks, at 1280x800 and 1920x1080.
//! Prints the mean and the 99th percentile of a tick and its share of one
//! core's second. Run with --release, under `taskset -c 0` for one core.

use std::time::Instant;

use desktop_screen_proofs::desk::{paint_seen, set_battery_state};
use desktop_screen_proofs::render::layout::menubar_height;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::render::{paint_chrome_in, Changed};
use desktop_screen_proofs::state::Context;

const TICKS: usize = 600;

/// Percent, present, discharging, AC known and offline, minutes known.
fn word(percent: i64) -> i64 {
    percent | 1 << 8 | 1 << 10 | 1 << 12 | 1 << 13 | 150 << 16
}

fn ticks(ctx: &mut Context) -> Vec<u64> {
    set_scale(ctx.scale);
    let mut times = Vec::with_capacity(TICKS);
    for i in 0..2 * TICKS {
        set_battery_state(word(90 - (i / 30) as i64 % 80));
        let strip = Changed::Part(0, 0, ctx.width, menubar_height());
        let begun = Instant::now();
        let _ = paint_chrome_in(ctx, strip);
        if i >= TICKS {
            times.push(begun.elapsed().as_micros() as u64);
        }
    }
    times
}

fn main() {
    for (w, h) in [(1280, 800), (1920, 1080)] {
        let mut times = Vec::new();
        set_battery_state(word(90));
        paint_seen(w, h, |c| times = ticks(c), |_| ());
        times.sort_unstable();
        let mean = times.iter().sum::<u64>() as f64 / TICKS as f64;
        let p99 = times[TICKS * 99 / 100] as f64;
        println!(
            "bar tick at {w}x{h}: mean {:.3} ms, p99 {:.3} ms, {:.3}% of a core's second",
            mean / 1000.0,
            p99 / 1000.0,
            mean / 10_000.0
        );
    }
}
