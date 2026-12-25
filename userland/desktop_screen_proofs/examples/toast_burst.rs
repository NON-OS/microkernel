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

//! Twenty notices in one burst, on the host: what the shell paints to show
//! them, painted the way it was (the whole chrome after each notice, as the
//! notify handler did) and the way it is (each put up, then the panel's
//! part of the chrome once, as the loop does after the inbox drains), at
//! 1920x1080 and 3840x2160. Prints the mean and the 99th percentile of a
//! burst. Run with --release on one core.

use std::time::Instant;

use demo_screen_proofs::desk::paint_seen;
use demo_screen_proofs::render::chrome::paint_chrome;
use demo_screen_proofs::render::sync_toast_layer;
use demo_screen_proofs::render::ui_font::set_scale;
use demo_screen_proofs::state::toast::{UptimeMs, TOAST_LIFETIME_MS};
use demo_screen_proofs::state::{Context, NotifyLevel};

const BURSTS: usize = 40;

/// One burst of twenty, at `now`, shown as `each_painted` says.
fn burst(ctx: &mut Context, now: i64, each_painted: bool) -> u64 {
    let begun = Instant::now();
    for i in 0..20 {
        let text = format!("Notice {i:02} of 20 at {now}");
        ctx.toasts.push(text.as_bytes(), NotifyLevel::Info, UptimeMs(now));
        if each_painted {
            paint_chrome(ctx);
        }
    }
    if !each_painted {
        sync_toast_layer(ctx);
    }
    begun.elapsed().as_micros() as u64
}

fn run(w: u32, h: u32) {
    for (way, each) in [("each painted", true), ("put up, panel once", false)] {
        let mut times = Vec::with_capacity(BURSTS);
        paint_seen(
            w,
            h,
            |c| {
                set_scale(c.scale);
                for b in 0..2 * BURSTS {
                    // Every toast of the last burst gone, so each burst is alike.
                    let now = 8_000_000 + b as i64 * 100 * TOAST_LIFETIME_MS;
                    while !c.toasts.is_empty() || c.toasts.waiting() > 0 {
                        c.toasts.clear();
                        c.toasts.expire(UptimeMs(now));
                    }
                    let t = burst(c, now, each);
                    if b >= BURSTS {
                        times.push(t);
                    }
                }
            },
            |_| (),
        );
        times.sort_unstable();
        let mean = times.iter().sum::<u64>() / BURSTS as u64;
        let p99 = times[BURSTS * 99 / 100];
        println!(
            "twenty notices at {w}x{h}, {way}: mean {:.2} ms, p99 {:.2} ms",
            mean as f64 / 1000.0,
            p99 as f64 / 1000.0
        );
    }
}

fn main() {
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        run(w, h);
    }
}
