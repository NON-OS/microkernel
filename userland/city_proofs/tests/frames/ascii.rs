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
//! The ASCII look (city_neon ascii.rs): a dark cell stays empty, a bright
//! one takes the densest character of the ramp, an edge through a cell takes the
//! stroke along it, and the type is drawn cell for cell, clipped at the
//! the edges of screen, in the ink of the cell over its ground.

use city_neon::ascii::{set, CELL};
use city_neon::ascii_face::{CHARS, FACE};
use city_neon::Neon;

const N: usize = CELL.0 * CELL.1;

fn ch(pixels: &[u32]) -> u8 {
    CHARS[set(pixels).face as usize]
}

/// A cell lit by `lit(x, y)`, white where it holds and black elsewhere.
fn cell(lit: impl Fn(usize, usize) -> bool) -> Vec<u32> {
    (0..N).map(|i| if lit(i % CELL.0, i / CELL.0) { 0x00FF_FFFF } else { 0 }).collect()
}

#[test]
fn the_night_is_empty_and_light_is_dense() {
    assert_eq!(ch(&[0x0008_0A0C; N]), b' ', "the night between towers");
    assert_eq!(ch(&[0x00FF_FFFF; N]), b'@', "a lit face");
    let dim = ch(&[0x0040_4040; N]);
    assert!(dim != b' ' && dim != b'@', "a dim wall is a light character, not {}", dim as char);
}

#[test]
fn an_edge_takes_the_stroke_along_it() {
    assert_eq!(ch(&cell(|x, _| x >= CELL.0 / 2)), b'|', "a tower's side");
    assert_eq!(ch(&cell(|_, y| y >= CELL.1 / 2)), b'_', "a roof line");
    assert_eq!(ch(&cell(|x, y| x >= CELL.0 / 2 && y >= CELL.1 / 2)), b'/');
    assert_eq!(ch(&cell(|x, y| x < CELL.0 / 2 && y >= CELL.1 / 2)), b'\\');
}

#[test]
fn the_ink_is_the_brightest_pixel_s_hue_and_never_darker_than_the_ground() {
    let mut px = vec![0x0004_0810u32; N];
    px[5] = 0x0000_C0FF;
    let t = set(&px);
    assert_eq!(t.ink & 0xFF, 0xFF, "blue kept");
    assert_eq!(t.ink >> 16, 0, "no red added");
    assert!(t.ground < t.ink);
}

/// Every screen pixel of a cell is the bit of its glyph, k times larger: ink
/// where lit, ground elsewhere; nothing outside the screen is written.
#[test]
fn present_ascii_draws_each_cell_s_glyph_k_times_larger_and_clips() {
    for (pw, ph, k, (w, h), off) in [
        (8, 16, 2, (16, 32), (0, 0)),
        (12, 10, 2, (21, 17), (1, 1)),
        (4, 8, 4, (16, 32), (0, 0)),
        (12, 10, 4, (45, 37), (2, 3)),
    ] {
        let mut n = Neon::new();
        n.g.w = pw;
        n.g.h = ph;
        n.out = (0..(pw * ph) as u32).map(|i| (i * 0x0003_0507) & 0x00FF_FFFF).collect();
        let mut got = vec![7u32; w * h];
        n.present_ascii(&mut got, w, (w, h), off, k);
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as isize - off.0 as isize, y as isize - off.1 as isize);
                let inside = px >= 0 && py >= 0 && (px as usize) < pw * k && (py as usize) < ph * k;
                if !inside {
                    assert_eq!(got[y * w + x], 7, "({x}, {y}) is outside the picture");
                    continue;
                }
                let (sx, sy) = (px as usize / k, py as usize / k);
                let (cx, cy) = (sx / CELL.0 * CELL.0, sy / CELL.1 * CELL.1);
                let pixels: Vec<u32> = (cy..(cy + CELL.1).min(ph))
                    .flat_map(|r| n.out[r * pw + cx..r * pw + (cx + CELL.0).min(pw)].to_vec())
                    .collect();
                let t = set(&pixels);
                let (dx, dy) = (px as usize - cx * k, py as usize - cy * k);
                let bit = FACE[t.face as usize][dy * 16 / (CELL.1 * k)]
                    >> (7 - dx * 8 / (CELL.0 * k))
                    & 1;
                let want = 0xFF00_0000 | if bit == 1 { t.ink } else { t.ground };
                assert_eq!(got[y * w + x], want, "({x}, {y}) of {pw}x{ph} at {k}x");
            }
        }
    }
}
