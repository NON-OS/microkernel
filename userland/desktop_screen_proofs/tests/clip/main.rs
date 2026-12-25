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

//! The shell's own primitives keep to the rows a paint may change (toolkit
//! paint/clip.rs), as the toolkit's do: the rectangle fill and the kept
//! picture laid over what is there each draw over a patterned surface once
//! with every row open and once with a band of rows only, and inside the
//! band the two are the same pixel for pixel while outside it the pattern
//! is left as it was. Its own binary: the rows are the process's.

use desktop_screen_proofs::render::blit::blit_means;
use desktop_screen_proofs::render::fill::fill_rect;
use nonos_toolkit::paint::clip;

const W: u32 = 96;
const H: u32 = 80;

type Painter = (&'static str, fn(u64));

fn surface(va: u64) -> (u64, u32, u32, u32) {
    (va, W * 4, W, H)
}

fn painters() -> Vec<Painter> {
    vec![
        ("fill_rect", |va| fill_rect(surface(va), (6, 4, 80, 70), 0xFF44_8822)),
        ("blit_means", |va| {
            let means = (0..48 * 60)
                .map(|i| (i % 5 != 0).then_some([(i % 256) as u8, 90, 200, (i * 3 % 256) as u8]))
                .collect();
            blit_means(surface(va), (10, 8), &((48, 60), means));
        }),
    ]
}

fn pattern() -> Vec<u32> {
    (0..W * H).map(|i| 0xFF00_0000 | i.wrapping_mul(2_654_435_761) & 0x00FF_FFFF).collect()
}

fn drawn(paint: fn(u64), rows: (u32, u32)) -> Vec<u32> {
    let mut px = pattern();
    clip::set_rows(rows.0, rows.1);
    paint(px.as_mut_ptr() as u64);
    clip::every_row();
    px
}

#[test]
fn the_shell_s_primitives_keep_to_the_rows_a_paint_may_change() {
    let bands = [(0, 1), (0, 20), (33, 34), (30, 60), (70, H), (H - 1, H), (40, 40), (60, 500)];
    let mut wrong = Vec::new();
    for (name, paint) in painters() {
        let (whole, base) = (drawn(paint, (0, u32::MAX)), pattern());
        assert_ne!(whole, base, "{name} draws nothing, so it proves nothing");
        for (top, bottom) in bands {
            let band = drawn(paint, (top, bottom));
            for y in 0..H {
                let row = (y * W) as usize..((y + 1) * W) as usize;
                let inside = y >= top && y < bottom;
                let want = if inside { &whole[row.clone()] } else { &base[row.clone()] };
                if band[row] != *want {
                    wrong.push(format!("{name}, rows {top}..{bottom}: row {y}"));
                    break;
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
