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

//! Any bytes as a font a page serves: the WOFF2 and WOFF unwrapping (WOFF2's
//! Brotli stream and its glyf, loca and hmtx reconstruction among it), the
//! face parse, and, once a face installs, measuring and drawing text in it
//! at several sizes, the kerning read from its tables and the rasterizer
//! fed its outlines. Nothing may panic or run on (a hang is a libFuzzer
//! timeout), and nothing drawn may land outside the clip.

#![no_main]

use capsule_browser_proofs::browser::fonts::{
    clear, draw_text, family_key, ingest_font, measure_text, TextRun, NO_CLIP,
};
use libfuzzer_sys::fuzz_target;
use nonos_app_skeleton::PaintBuffer;

const TEXT: &str = "Wave AVAT fi ffl 0123 {}[]@&%? \u{c0}\u{e7}\u{df} \u{2014}\u{2026} \u{fb01}";
const W: usize = 160;
const H: usize = 48;
/// The clip drawn into: a margin of untouched pixels on every side.
const CLIP: [i32; 4] = [8, 8, (W - 8) as i32, (H - 8) as i32];

fuzz_target!(|data: &[u8]| {
    clear();
    let key = family_key("fuzzed");
    if !ingest_font(key, data.to_vec()) {
        return;
    }
    for px in [0.5, 11.0, 37.5, 300.0] {
        let _ = measure_text(key, false, false, TEXT, px, 0.0);
        let _ = measure_text(key, true, true, TEXT, px, 1.5);
    }
    for (px, bold, italic) in [(16.0, false, false), (29.0, true, true), (90.0, false, true)] {
        let mut pixels = vec![0u32; W * H];
        let mut fb = PaintBuffer { pixels: &mut pixels, stride_words: W as u32, width: W as u32, height: H as u32 };
        let run = TextRun { key, mono: false, bold, italic, x: -20, top_y: 4, px, spacing: 0.0, clip: CLIP };
        draw_text(&mut fb, run, TEXT, 0xff20_3040);
        for (i, p) in pixels.iter().enumerate() {
            let (x, y) = ((i % W) as i32, (i / W) as i32);
            let inside = x >= CLIP[0] && x < CLIP[2] && y >= CLIP[1] && y < CLIP[3];
            assert!(inside || *p == 0, "drew at ({x}, {y}), outside the clip");
        }
        let mut pixels = vec![0u32; W * H];
        let mut fb = PaintBuffer { pixels: &mut pixels, stride_words: W as u32, width: W as u32, height: H as u32 };
        let run = TextRun { key, mono: false, bold, italic, x: 2, top_y: -6, px, spacing: 0.0, clip: NO_CLIP };
        draw_text(&mut fb, run, TEXT, 0xff20_3040);
    }
    clear();
});
