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

//! The desktop with no graphics card, on the host: bench/no_gpu.rs's desk
//! of five windows under the shell's chrome, composed by the compositor's
//! own code and copied to a plain framebuffer, at 1024x768 (a screen with
//! no GPU driver), 1920x1080 and 3840x2160. Run it with --release on one
//! core:
//!
//!     taskset -c 0 cargo run --release --example no_gpu [frames]
//!
//! One line an act and size, the frame and its two parts, composing and
//! the copy to the framebuffer, and the pixels a frame touched:
//!
//!     no gpu drag 1920x1080: frame median 1.23 ms, 99th 2.34 ms, compose 1.0 ms, copy 0.2 ms, 1234567 px a frame
//!
//! and the same desk without the chrome, to say what the chrome costs.

use compositor_proofs::bench::clock::Clock;
use compositor_proofs::bench::no_gpu::{desk, step, Act};
use compositor_proofs::bench::run::spread;

const SIZES: [(u32, u32); 3] = [(1024, 768), (1920, 1080), (3840, 2160)];

fn main() {
    let frames = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(240u32);
    for chrome in [true, false] {
        let with = if chrome { "" } else { " without chrome" };
        for (w, h) in SIZES {
            for act in Act::ALL {
                let clock = Clock::new();
                let mut d = desk(w, h, chrome);
                d.frame(&clock);
                let recs: Vec<_> = (0..frames)
                    .map(|i| {
                        step(&mut d, act, i);
                        d.frame(&clock)
                    })
                    .collect();
                let (p50, p99) = spread(&recs, |s| s.total);
                let (c50, _) = spread(&recs, |s| s.composite);
                let (f50, _) = spread(&recs, |s| s.flip);
                let px = recs.iter().map(|r| r.pixels).sum::<u64>() / u64::from(frames.max(1));
                println!(
                    "no gpu {}{with} {w}x{h}: frame median {:.2} ms, 99th {:.2} ms, compose {:.2} ms, copy {:.2} ms, {px} px a frame",
                    act.name(),
                    p50 as f64 / 1e6,
                    p99 as f64 / 1e6,
                    c50 as f64 / 1e6,
                    f50 as f64 / 1e6,
                );
            }
        }
    }
}
