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
//! A face whose outline gives a glyph a box whose extent is not a number,
//! as the glyph_tables fuzz target found it: such a box once counted as no
//! pixels, passed the glyph cap, and reached the rasteriser, which
//! subtracted its edges as i32 and overflowed. The face is drawn here as the
//! target drew it, and must draw without a panic. The fixture is that fuzz
//! input, minimised: three bytes the target reads, then a face mutated from
//! one of the faces in toolkit/assets/fonts, under the SIL Open Font
//! License beside them.

use nonos_toolkit::font::ttf::{clear_glyph_cache, draw_text_with, measure_with, FontRef};

const INPUT: &[u8] = include_bytes!("../fixtures/fonts/glyph-box-nan.face");

#[test]
fn a_glyph_box_that_is_not_a_number_draws_without_a_panic() {
    let [a, b, s, face @ ..] = INPUT else { panic!("the fixture is a fuzz input") };
    let font = FontRef::try_from_slice(face).expect("the face parses");
    let start = u32::from(u16::from_le_bytes([*a, *b]));
    let text: String = (start..start + 48).filter_map(char::from_u32).collect();
    let px = [0.5, 9.0, 31.0, 140.0, 1500.0][usize::from(*s) % 5];
    let _ = measure_with(&font, &text, px);
    let stride = 96 + 32;
    let mut buf = vec![0u32; stride * 64];
    let _ = draw_text_with(&font, &mut buf, stride, 96, 64, -8, -4, &text, 0xff10_2030, px);
    clear_glyph_cache();
}
