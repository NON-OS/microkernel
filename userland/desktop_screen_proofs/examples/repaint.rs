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

//! The shell's share of the time from a click to the frame that shows it:
//! the chrome painted again after a menubar menu opens and after it
//! closes, by the shell's own code on the host, at 1920x1080, 2560x1440
//! and 3840x2160. Prints the mean and the 99th percentile. The compositor's
//! copy to the screen and the wait for the display are not in it; a booted
//! frame trace holds those. Run with --release.

use std::time::Instant;

use demo_screen_proofs::desk::paint_seen;
use demo_screen_proofs::render::chrome::paint_chrome;
use demo_screen_proofs::render::ui_font::set_scale;
use demo_screen_proofs::state::Context;

/// Clicks timed at each size, after as many to warm the caches.
const CLICKS: usize = 200;

/// The clicks, on the context the shell built, before it paints it once more.
fn clicks(ctx: &mut Context) -> Vec<u64> {
    set_scale(ctx.scale);
    let mut times = Vec::with_capacity(CLICKS);
    for i in 0..2 * CLICKS {
        ctx.menubar.open = if i % 2 == 0 { Some(0) } else { None };
        let begun = Instant::now();
        paint_chrome(ctx);
        if i >= CLICKS {
            times.push(begun.elapsed().as_micros() as u64);
        }
    }
    times
}

fn run(w: u32, h: u32) {
    let mut times = Vec::new();
    let (_, scale) = paint_seen(w, h, |c| times = clicks(c), |c| c.scale);
    times.sort_unstable();
    let mean = times.iter().sum::<u64>() / CLICKS as u64;
    let p99 = times[CLICKS * 99 / 100];
    println!(
        "chrome after a menu click at {w}x{h}, scale {scale} quarters: mean {:.2} ms, p99 {:.2} ms",
        mean as f64 / 1000.0,
        p99 as f64 / 1000.0
    );
}

fn main() {
    for (w, h) in [(1920, 1080), (2560, 1440), (3840, 2160)] {
        run(w, h);
    }
}
