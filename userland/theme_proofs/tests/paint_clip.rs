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

//! Every primitive that writes pixels keeps to the rows a paint may change
//! (toolkit paint/clip.rs), the slanted text too. Each painter draws over a
//! patterned buffer once with every row open and once with a band of rows
//! only, at bands across,
//! above, below and inside what it draws: inside the band the two are the
//! same pixel for pixel, and outside it the pattern is left as it was. Its
//! own binary: the rows are the process's.

use nonos_toolkit::font::ttf;
use nonos_toolkit::paint::{clip, PaintBuffer};

const W: u32 = 160;
const H: u32 = 120;

type Painter = (&'static str, fn(&mut PaintBuffer));

fn rgba() -> Vec<u8> {
    (0..32 * 32).flat_map(|i| [(i * 7) as u8, (i * 3) as u8, 200, (i % 256) as u8]).collect()
}

fn painters() -> Vec<Painter> {
    vec![
        ("fill_rect", |b| b.fill_rect(10, 10, 120, 90, 0xFF33_6699)),
        ("blend_px", |b| (0..H).for_each(|y| b.blend_px(y, y, 0x8011_2233))),
        ("blend_rect", |b| b.blend_rect(5, 20, 140, 70, 0x80FF_8800)),
        ("blend_rect_opaque", |b| b.blend_rect(5, 20, 140, 70, 0xFFFF_8800)),
        ("clear", |b| b.clear(0xFF00_0000)),
        ("circle", |b| b.circle(80, 60, 45, 0xC0AA_0000)),
        ("ring", |b| b.ring(80, 60, 45, 6, 0xC000_AA00)),
        ("gradient_v", |b| b.gradient_v(0, 0, W, H, 0xFF00_0000, 0xFFFF_FFFF)),
        ("gradient_h", |b| b.gradient_h(0, 0, W, H, 0xFF00_00FF, 0xFFFF_0000)),
        ("line", |b| b.line(0, 0, W as i32 - 1, H as i32 - 1, 0xFFFF_FFFF)),
        ("line_aa", |b| b.line_aa(3, 110, 150, 4, 0xFFFF_FF00)),
        ("polyline_aa", |b| b.polyline_aa(&[(5, 5), (150, 60), (20, 115)], 0xFF00_FFFF)),
        ("panel", |b| b.panel(12, 8, 130, 100, 14, 0xFF20_2020, 0xFF80_8080)),
        ("ring_arc", |b| b.ring_arc(80, 60, 50, 8, 3, 4, 0xFFAA_55FF)),
        ("fill_round", |b| b.fill_round(15, 12, 125, 95, 20, 0xE055_AA55)),
        ("fill_round_clipped", |b| b.fill_round_clipped(15, -10, 125, 95, 20, 0xE055_AA55)),
        ("stroke_round", |b| b.stroke_round(15, 12, 125, 95, 20, 3, 0xFFDD_DDDD)),
        ("shadow_round", |b| b.shadow_round(25, 20, 100, 70, 16, 12, 0x9000_0000)),
        ("blit_rgba8_scaled", |b| b.blit_rgba8_scaled(10, 10, 130, 95, &rgba(), 32, 32)),
        ("text", |b| b.text(4, 30, b"Clipped rows", 0xFFFF_FFFF)),
        ("text_scaled", |b| b.text_scaled(4, 20, b"Rows", 0xFFFF_FFFF, 4)),
        ("text_ttf", |b| {
            b.text_ttf(4, 20, "Clipped rows", 0xFFFF_FFFF, 40.0);
        }),
        ("draw_text_sheared", |b| {
            let face = ttf::builtin_face(false, false).expect("the built-in face");
            let (stride, w, h) = (b.stride_words as usize, b.width, b.height);
            let at = (4, 40, "Slanted rows", 0xFFFF_FFFF);
            ttf::draw_text_sheared(
                face,
                b.pixels,
                stride,
                w,
                h,
                at.0,
                at.1,
                at.2,
                at.3,
                36.0,
                0.0,
                ttf::OBLIQUE,
            );
        }),
        ("text_ttf_mono", |b| {
            b.text_ttf_mono(4, 60, "mono rows", 0xFFEE_EE00, 36.0);
        }),
    ]
}

fn pattern() -> Vec<u32> {
    (0..W * H).map(|i| 0xFF00_0000 | i.wrapping_mul(2_654_435_761) & 0x00FF_FFFF).collect()
}

fn drawn(paint: fn(&mut PaintBuffer), rows: (u32, u32)) -> Vec<u32> {
    let mut px = pattern();
    clip::set_rows(rows.0, rows.1);
    paint(&mut PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H });
    clip::every_row();
    px
}

#[test]
fn every_painter_keeps_to_the_rows_a_paint_may_change() {
    let bands = [(0, 1), (0, 25), (30, 31), (40, 75), (100, H), (H - 1, H), (50, 50), (90, 400)];
    let mut wrong = Vec::new();
    for (name, paint) in painters() {
        let (whole, base) = (drawn(paint, (0, u32::MAX)), pattern());
        assert_ne!(whole, base, "{name} draws nothing, so it proves nothing");
        for (top, bottom) in bands {
            let band = drawn(paint, (top, bottom));
            for y in 0..H {
                let row = (y * W) as usize..((y + 1) * W) as usize;
                let want =
                    if y >= top && y < bottom { &whole[row.clone()] } else { &base[row.clone()] };
                if band[row] != *want {
                    wrong.push(format!("{name}, rows {top}..{bottom}: row {y}"));
                    break;
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(clip::rows(), (0, u32::MAX), "every row is open again");
}
