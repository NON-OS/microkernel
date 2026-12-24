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
//! An SVG path is flattened to at most MAX_POINTS points. Each smooth
//! quadratic of a few bytes flattens to sixteen points, so a path of a
//! megabyte once asked for tens of megabytes of points before any budget
//! saw it, and its device copy, dashes and outline as much again. This
//! binary counts the heap a decode takes to show the cap holds.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use capsule_browser_proofs::browser::image::decode::{decode_body, natural};

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system allocator with the layout it came
// with; the counters only add and take away sizes, and touch no block.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = HELD.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(now, Ordering::SeqCst);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// A 64 by 64 SVG of one filled path: a moveto and `repeats` pairs of
/// smooth quadratics, `t1 1t1 -1`, each pair ten bytes.
fn zigzag(repeats: usize) -> Vec<u8> {
    let mut svg = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"64\" viewBox=\"0 0 64 64\"><path d=\"M0 32",
    );
    for _ in 0..repeats {
        svg.push_str("t1 1t1 -1");
    }
    svg.push_str("\" fill=\"#f00\" stroke=\"#00f\"/></svg>");
    svg.into_bytes()
}

fn peak_of(file: &[u8]) -> usize {
    let nat = natural(file).expect("an SVG of 64 by 64");
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let _ = decode_body(file, nat);
    PEAK.load(Ordering::SeqCst).saturating_sub(before)
}

#[test]
fn a_megabyte_path_is_held_to_its_point_cap() {
    // About 220,000 pairs, 2.2 MB of path data: 7 million points uncapped.
    let file = zigzag(220_000);
    let grew = peak_of(&file);
    assert!(grew < 48 << 20, "decoding took {grew} bytes");
}

#[test]
fn a_small_path_still_draws() {
    let file = zigzag(8);
    let nat = natural(&file).expect("an SVG of 64 by 64");
    let d = decode_body(&file, nat).expect("a small zigzag decodes");
    assert_eq!((d.w, d.h), (64, 64));
    assert!(d.px.iter().any(|&p| p >> 24 != 0), "the path drew nothing");
}
