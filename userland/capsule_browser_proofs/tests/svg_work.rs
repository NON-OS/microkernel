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

//! Geometry the SVG decoder builds is paid for from its work budget even
//! when nothing paints, and a dashed stroke stops cutting dashes once its
//! parts are full. This binary counts what a decode allocates, which
//! follows how much geometry it built.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use capsule_browser_proofs::browser::image::decode::{decode_body, natural};

struct Counting;

static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system allocator with the layout it came
// with; the counters only add, and touch no block.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::SeqCst);
        CALLS.fetch_add(1, Ordering::SeqCst);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

const HEAD: &str =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"64\" viewBox=\"0 0 64 64\">";

/// Bytes and allocations one decode of `file` takes.
fn cost_of(file: &[u8]) -> (usize, usize) {
    let nat = natural(file).expect("an SVG of 64 by 64");
    let (b, c) = (BYTES.load(Ordering::SeqCst), CALLS.load(Ordering::SeqCst));
    let _ = decode_body(file, nat);
    (BYTES.load(Ordering::SeqCst) - b, CALLS.load(Ordering::SeqCst) - c)
}

/// One unpainted path of about 64 KB, used a hundred thousand times through
/// five levels of groups of ten uses each.
fn fan_out() -> Vec<u8> {
    let mut svg = String::from(HEAD);
    svg.push_str("<defs><path id=\"p\" fill=\"none\" d=\"M0 0");
    for _ in 0..2_400 {
        svg.push_str(" L1.0000000000 1.0000000000");
    }
    svg.push_str("\"/>");
    for (level, below) in [("a", "p"), ("b", "a"), ("c", "b"), ("d", "c"), ("e", "d")] {
        svg.push_str(&format!("<g id=\"{level}\">"));
        for _ in 0..10 {
            svg.push_str(&format!("<use href=\"#{below}\"/>"));
        }
        svg.push_str("</g>");
    }
    svg.push_str("</defs><use href=\"#e\"/></svg>");
    svg.into_bytes()
}

/// `subpaths` lines 60 long, stroked with a dash a thousandth long.
fn dashes(subpaths: usize) -> Vec<u8> {
    let mut svg = String::from(HEAD);
    svg.push_str("<path fill=\"none\" stroke=\"#00f\" stroke-dasharray=\"0.001\" d=\"");
    for i in 0..subpaths {
        svg.push_str(&format!("M2 {}h60", i % 60 + 2));
    }
    svg.push_str("\"/></svg>");
    svg.into_bytes()
}

#[test]
fn an_unpainted_path_used_many_times_is_paid_for() {
    let (bytes, _) = cost_of(&fan_out());
    assert!(bytes < 1 << 30, "decoding allocated {bytes} bytes");
}

#[test]
fn a_dashed_stroke_stops_dashing_when_its_parts_are_full() {
    let (_, calls) = cost_of(&dashes(2_000));
    assert!(calls < 2_000_000, "decoding allocated {calls} times");
}

#[test]
fn a_few_dashed_lines_still_draw() {
    let mut svg = String::from(HEAD);
    svg.push_str("<path fill=\"none\" stroke=\"#00f\" stroke-width=\"4\" stroke-dasharray=\"4 2\" d=\"M2 8h60M2 30h60\"/></svg>");
    let file = svg.into_bytes();
    let nat = natural(&file).expect("an SVG of 64 by 64");
    let d = decode_body(&file, nat).expect("a dashed line decodes");
    assert!(d.px.iter().any(|&p| p >> 24 != 0), "the dashes drew nothing");
}
