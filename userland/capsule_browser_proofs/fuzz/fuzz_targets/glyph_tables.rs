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
//! Any bytes as a font face, drawn through the toolkit's own glyph path
//! (font/ttf: draw_glyph, its area cap, the rasteriser and the glyph cache)
//! over ttf-parser's cmap and glyf: a run of characters the bytes choose is
//! measured and drawn at sizes up to 1500 px. Nothing may panic or run on;
//! a glyph the cmap names past the face's count has no outline; nothing is drawn
//! past the width the text is clipped to; and the glyph cache stays within
//! its budget.

#![no_main]

use ab_glyph::Font;
use libfuzzer_sys::fuzz_target;
use nonos_toolkit::font::ttf::{
    clear_glyph_cache, draw_text_with, glyph_cache_bytes, measure_with, FontRef, GLYPH_CACHE_BUDGET,
};

const W: u32 = 96;
const H: u32 = 64;
/// Columns past W in each row, which nothing may draw into.
const MARGIN: usize = 32;

fuzz_target!(|data: &[u8]| {
    let [a, b, s, face @ ..] = data else { return };
    // ttf-parser asserts, in a debug build only, that no length read passes
    // 4 GiB, where the release build refuses the read: a collection that
    // names more faces than that is not handed to it here.
    let faces =
        face.get(8..12).map_or(0, |n| u64::from(u32::from_be_bytes([n[0], n[1], n[2], n[3]])));
    if face.starts_with(b"ttcf") && 12 + faces * 4 > u64::from(u32::MAX) {
        return;
    }
    let Ok(font) = FontRef::try_from_slice(face) else { return };
    // A run of 48 characters from a start the bytes choose, across the BMP.
    let start = u32::from(u16::from_le_bytes([*a, *b]));
    let text: String = (start..start + 48).filter_map(char::from_u32).collect();
    let count = font.glyph_count();
    for ch in text.chars() {
        // ttf-parser's cmap may name a glyph past the face's count; such a
        // glyph must have no outline, so that it draws nothing.
        let id = font.glyph_id(ch);
        if usize::from(id.0) >= count {
            assert!(font.outline(id).is_none(), "glyph {} of {count} has an outline", id.0);
        }
    }
    let px = [0.5, 9.0, 31.0, 140.0, 1500.0][usize::from(*s) % 5];
    let _ = measure_with(&font, &text, px);
    let stride = W as usize + MARGIN;
    let mut buf = vec![0u32; stride * H as usize];
    let _ = draw_text_with(&font, &mut buf, stride, W, H, -8, -4, &text, 0xff10_2030, px);
    for (i, p) in buf.iter().enumerate() {
        assert!(i % stride < W as usize || *p == 0, "drew past the clip at column {}", i % stride);
    }
    assert!(glyph_cache_bytes() <= GLYPH_CACHE_BUDGET, "cache holds {}", glyph_cache_bytes());
    clear_glyph_cache();
});
