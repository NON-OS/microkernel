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

//! The official mark filled from the brand kit path: the tile is a rounded
//! rectangle, the zero has two open counters and a slash, the logo is the
//! tile with the zero knocked out, and the edges are shaded at every size.
//! BRAND_SHOTS=dir writes the tile, the zero and the logo as PGM.

use nonos_brand_spec::logo::{HEIGHT, PATH, WIDTH};
use nonos_brand_spec::path::Edges;

fn fill(from: usize, to: usize, w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * h];
    Edges::of(PATH, from, to).fill(WIDTH, HEIGHT, w, h, &mut out);
    out
}

fn save(name: &str, w: usize, h: usize, px: &[u8]) {
    let Ok(dir) = std::env::var("BRAND_SHOTS") else { return };
    let mut out = format!("P5 {w} {h} 255\n").into_bytes();
    out.extend_from_slice(px);
    std::fs::write(format!("{dir}/{name}_{w}x{h}.pgm"), out).expect("written");
}

#[test]
fn the_kit_mark_fills_as_a_tile_with_a_slashed_zero() {
    let (w, h) = (450, 500);
    let tile = fill(0, 1, w, h);
    let zero = fill(1, 16, w, h);
    let logo = fill(0, 16, w, h);
    save("tile", w, h, &tile);
    save("zero", w, h, &zero);
    save("logo", w, h, &logo);
    let at = |b: &[u8], x: usize, y: usize| b[y * w + x];
    /* The tile fills its corners' insides, and its rounded corners stay open. */
    assert_eq!(at(&tile, 225, 20), 255);
    assert_eq!(at(&tile, 2, 2), 0);
    /* The zero: its ring left and right, a counter open, its slash through the middle. */
    assert_eq!(at(&zero, 143, 250), 255);
    assert_eq!(at(&zero, 303, 250), 255);
    assert_eq!(at(&zero, 180, 220), 0);
    assert_eq!(at(&zero, 223, 250), 255);
    /* The logo is the tile with the zero knocked out. */
    assert_eq!(at(&logo, 143, 250), 0);
    assert_eq!(at(&logo, 180, 220), 255);
}

#[test]
fn small_marks_have_shaded_edges() {
    let z = fill(1, 16, 45, 50);
    assert!(z.iter().filter(|&&c| c > 0 && c < 255).count() > 30);
}
