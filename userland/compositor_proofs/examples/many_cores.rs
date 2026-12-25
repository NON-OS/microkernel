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

//! The compositor on one core and on several, on the host: the desk of ten
//! windows at 3840x2160 (bench/five.rs desk_of), a whole frame and a
//! window's drag composed with the compositor's own code, its bands
//! painted on 1, 2, 4 or 8 threads (bench/many.rs), which join before the
//! frame would be shown, so no frame is shown half painted. Every pixel is
//! checked against the one thread's. The threads are started for each
//! frame, as std makes them; the copy to the screen is not timed. Run it with --release:
//!
//!     cargo run --release --example many_cores [frames]
//!
//! One line a scene and thread count, the frame's median and 99th:
//!
//!     many cores whole frame 3840x2160 on 8 threads: median 1.23 ms, 99th 2.34 ms

use std::time::Instant;

use compositor_proofs::bench::desk::Desk;
use compositor_proofs::bench::five::{desk_of, step_of, Kind};
use compositor_proofs::bench::many::compose_on;
use compositor_proofs::damage::Rect;

const W: u32 = 3840;
const H: u32 = 2160;
const WINDOWS: u32 = 10;

/// `rect` composed on `threads` threads; how long it took, in ms.
fn compose(d: &mut Desk, rect: Rect, threads: usize) -> f64 {
    let t = Instant::now();
    compose_on(d, rect, threads);
    t.elapsed().as_secs_f64() * 1e3
}

fn spread(mut t: Vec<f64>) -> (f64, f64) {
    t.sort_by(|a, b| a.total_cmp(b));
    (t[(t.len() - 1) / 2], t[(t.len() - 1) * 99 / 100])
}

fn main() {
    let frames = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(120u32);
    let whole = Rect { x: 0, y: 0, width: W, height: H };
    for (scene, kind) in [("whole frame", None), ("drag front", Some(Kind::DragFront))] {
        let mut one = None;
        for threads in [1, 2, 4, 8] {
            let mut d = desk_of(W, H, WINDOWS);
            let _ = compose(&mut d, whole, 1);
            let mut times = Vec::new();
            for i in 0..frames {
                let rect = match kind {
                    None => whole,
                    Some(k) => {
                        step_of(&mut d, k, i, WINDOWS);
                        let r = d.damage.drain().unwrap_or(whole);
                        while d.damage.drain().is_some() {}
                        r
                    }
                };
                times.push(compose(&mut d, rect, threads));
            }
            match &one {
                None => one = Some(d.canvas.clone()),
                Some(px) => assert!(*px == d.canvas, "{scene} on {threads} threads differs"),
            }
            let (med, p99) = spread(times);
            println!("many cores {scene} {W}x{H} on {threads} threads: median {med:.2} ms, 99th {p99:.2} ms");
        }
    }
}
