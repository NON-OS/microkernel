// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The Ø drawn from its geometry: symmetric through its centre, its ring
//! open where the slash is not, the same shape at every size, edges shaded
//! rather than stepped, and a glow that falls off outward. BRAND_SHOTS=dir
//! writes the mark at each size as a grey PGM.

use nonos_brand_spec::mark::Mark;

const SIZES: [u32; 7] = [16, 32, 56, 96, 150, 432, 1024];

fn save(m: Mark) {
    let Ok(dir) = std::env::var("BRAND_SHOTS") else { return };
    let s = m.size();
    let mut out = format!("P5 {s} {s} 255\n").into_bytes();
    (0..s).for_each(|y| (0..s).for_each(|x| out.push(m.coverage(x, y))));
    std::fs::write(format!("{dir}/mark_{s}.pgm"), out).expect("written");
}

fn area(m: Mark) -> u64 {
    let s = m.size();
    (0..s).flat_map(|y| (0..s).map(move |x| m.coverage(x, y) as u64)).sum::<u64>() / s as u64
}

#[test]
fn the_mark_turns_onto_itself_through_its_centre() {
    for s in SIZES {
        let m = Mark::new(s);
        save(m);
        for y in 0..s {
            for x in 0..s {
                let (a, b) = (m.coverage(x, y) as i32, m.coverage(s - 1 - x, s - 1 - y) as i32);
                assert!((a - b).abs() <= 24, "size {s}: ({x}, {y}) {a} against {b}");
            }
        }
    }
}

#[test]
fn the_ring_and_the_slash_are_where_the_brand_puts_them() {
    let s = 1024;
    let m = Mark::new(s);
    /* The ring at its top and its left, the slash through the centre. */
    assert_eq!(m.coverage(512, 512 - 410), 255);
    assert_eq!(m.coverage(512 - 360, 512), 255);
    assert_eq!(m.coverage(512, 512), 255);
    /* The counter is open above left and below right of the slash. */
    assert_eq!(m.coverage(400, 400), 0);
    assert_eq!(m.coverage(624, 624), 0);
    /* Outside the ring, away from the slash ends, is empty. */
    assert_eq!(m.coverage(20, 20), 0);
    assert_eq!(m.coverage(1003, 1003), 0);
}

#[test]
fn every_size_covers_the_same_share_of_its_box() {
    let big = area(Mark::new(1024)) as f64 / 1024.0;
    for s in [56, 96, 150, 432] {
        let share = area(Mark::new(s)) as f64 / s as f64;
        assert!((share - big).abs() / big < 0.03, "size {s}: {share} of the box, against {big}");
    }
}

#[test]
fn edges_are_shaded_at_small_sizes() {
    let m = Mark::new(32);
    let partial =
        (0..32).flat_map(|y| (0..32).map(move |x| m.coverage(x, y))).filter(|&c| c > 0 && c < 255);
    assert!(partial.count() > 40, "a 32 pixel mark has shaded edges, not steps");
}

#[test]
fn the_glow_falls_off_outward() {
    /* Left of the ring, whose outer edge is at x = 23.25 on the centre row. */
    let m = Mark::new(256);
    let (near, far) = (m.glow(21, 128, 10), m.glow(16, 128, 10));
    assert!(near > far && far > 0, "glow {near} near, {far} further out");
    assert_eq!(m.glow(10, 128, 10), 0);
    assert_eq!(m.glow(28, 128, 10), 255);
}
