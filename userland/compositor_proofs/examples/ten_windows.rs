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

//! The desktop with ten windows open, on the host: each scene of
//! bench/five.rs composed by the compositor's own code at 1920x1080 and
//! 3840x2160 on a desk of ten (bench/five.rs desk_of), its frames timed as
//! the capsule's frame trace times them, and
//! the most heap the program held. Run it with --release on one core:
//!
//!     cargo run --release --example ten_windows [frames]
//!
//! One line a scene and size:
//!
//!     ten windows drag front 1920x1080: frame median 1.23 ms, 99th 2.34 ms, 1234567 px a frame
//!
//! at each size the first frame of the ten windows newly opened, each read
//! whole for opacity, over one desk a scene:
//!
//!     ten windows 3840x2160: the first frame of ten new windows median 9.87 ms, worst 10.12 ms
//!
//! and the most heap the compositor held past the apps' surfaces and the
//! screen it scans out, which a booted one has mapped:
//!
//!     ten windows 3840x2160: the compositor's own heap 31.7 MiB
//!
//! and last the heap: ten windows heap peak 98.7 MiB

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};

use compositor_proofs::bench::clock::Clock;
use compositor_proofs::bench::five::{desk_of, step_of, Kind};
use compositor_proofs::bench::run::spread;

/// Every block the program holds and the most it held.
struct Counted;
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);

// SAFETY: every block is the system allocator's, passed on unchanged; the
// counts are plain atomics and change no block.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: the layout is the caller's, as alloc asks.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = LIVE.fetch_add(l.size() as isize, Relaxed) + l.size() as isize;
            PEAK.fetch_max(now, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Relaxed);
        // SAFETY: the block and its layout are the caller's, from alloc.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOC: Counted = Counted;

/// How many windows the desk has open.
const WINDOWS: u32 = 10;

const SIZES: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

fn main() {
    let frames = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(240u32);
    for (w, h) in SIZES {
        let (mut own, mut firsts) = (0, Vec::new());
        for kind in Kind::ALL {
            let clock = Clock::new();
            PEAK.store(LIVE.load(Relaxed), Relaxed);
            let base = LIVE.load(Relaxed);
            let mut d = desk_of(w, h, WINDOWS);
            firsts.push(d.frame(&clock));
            // What the compositor held past the apps' surfaces and the
            // screen it scans out, which a booted one has mapped: taken each
            // frame, against the surfaces as they stand for it. The peak is
            // taken from after the apps' step, so a surface an app makes
            // anew before its old one is let go, as a resize does, is the
            // app's, not the compositor's.
            let recs: Vec<_> = (0..frames)
                .map(|i| {
                    step_of(&mut d, kind, i, WINDOWS);
                    PEAK.store(LIVE.load(Relaxed), Relaxed);
                    let rec = d.frame(&clock);
                    let outside = d.kernel.bytes() + d.scanout.capacity() * 4;
                    own = own.max(PEAK.load(Relaxed) - base - outside as isize);
                    rec
                })
                .collect();
            let (p50, p99) = spread(&recs, |s| s.total);
            let px = recs.iter().map(|r| r.pixels).sum::<u64>() / u64::from(frames.max(1));
            println!(
                "ten windows {} {w}x{h}: frame median {:.2} ms, 99th {:.2} ms, {px} px a frame",
                kind.name(),
                p50 as f64 / 1e6,
                p99 as f64 / 1e6,
            );
        }
        // The first frame of each desk: ten windows that have just opened,
        // each read whole for opacity and composed.
        let (f50, f99) = spread(&firsts, |s| s.total);
        println!(
            "ten windows {w}x{h}: the first frame of ten new windows median {:.2} ms, worst {:.2} ms",
            f50 as f64 / 1e6,
            f99 as f64 / 1e6,
        );
        let mib = own as f64 / (1 << 20) as f64;
        println!("ten windows {w}x{h}: the compositor's own heap {mib:.1} MiB");
    }
    println!("ten windows heap peak {:.1} MiB", PEAK.load(Relaxed) as f64 / (1 << 20) as f64);
}
