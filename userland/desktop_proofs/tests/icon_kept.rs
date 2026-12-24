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

//! An icon kept is the icon worked out: every icon of the shared set, at the
//! sizes the desktop draws and under an opaque and a half tint, blends to
//! the same pixels the first time (worked out and kept), the second (read
//! from what was kept) and as the mask drawn directly. The set of kept icons
//! stays inside its budget, dropped whole as it fills. Its own binary, so the
//! kept set is this test's alone.

use nonos_toolkit::icons::{draw, draw_mask, kept_bytes, mask, IconId, BUDGET};
use nonos_toolkit::paint::PaintBuffer;

const SIZES: [u32; 6] = [12, 16, 20, 24, 32, 48];
const TINTS: [u32; 2] = [0xFF3C_A0E6, 0x80F0_F0F0];
const GROUND: u32 = 0xFF20_2428;

/// `paint` on a ground the icon's size and 2 pixels more each side, drawn
/// at 2, 2, so a pixel outside the icon would show too.
fn drawn(size: u32, paint: impl FnOnce(&mut PaintBuffer)) -> Vec<u32> {
    let side = size + 4;
    let mut px = vec![GROUND; (side * side) as usize];
    paint(&mut PaintBuffer { pixels: &mut px, stride_words: side, width: side, height: side });
    px
}

#[test]
fn an_icon_kept_blends_to_the_pixels_of_the_icon_worked_out() {
    for id in IconId::ALL {
        for size in SIZES {
            for tint in TINTS {
                let at = format!("{:?} at {size} under {tint:#010x}", id);
                let direct = drawn(size, |fb| draw_mask(fb, mask(id), 2, 2, size, tint));
                let first = drawn(size, |fb| draw(fb, id, 2, 2, size, tint));
                let again = drawn(size, |fb| draw(fb, id, 2, 2, size, tint));
                assert!(first == direct, "{at}: the first draw differs from the mask's");
                assert!(again == direct, "{at}: the kept icon differs from the mask's");
                assert!(kept_bytes() <= BUDGET, "{at}: {} bytes kept", kept_bytes());
            }
        }
    }
    assert!(kept_bytes() > 0, "nothing was kept");
}
