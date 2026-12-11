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

//! What the code pane draws besides text: the marks for whitespace when
//! invisibles are on, and the digits of a line number for the gutter.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;

/// Mark whitespace when Settings, Editing has invisibles switched on.
///
/// Drawn as marks rather than glyphs so they cannot be confused with text a
/// document actually contains: a centred dot for a space, a short arrow for a
/// tab. Both in `c`, the disabled colour of the theme, which is the dimmest it
/// defines, because these are an aid and not content.
///
/// Line ends are not marked. The wrap loop consumes a newline before a column
/// is known for it, so marking one would need the position from before the
/// wrap, and a mark in the wrong column is worse than none.
pub(super) fn paint_invisible(
    fb: &mut PaintBuffer,
    ch: char,
    x: u32,
    ty: u32,
    adv: u32,
    lh: u32,
    c: u32,
) {
    let hair = scale().hair();
    match ch {
        ' ' => {
            fb.fill_rect(x + adv / 2, ty + lh / 2, hair, hair, c);
        }
        '\t' => {
            let y = ty + lh / 2;
            fb.fill_rect(x + hair, y, adv.saturating_sub(hair * 2), hair, c);
            fb.fill_rect(
                x + adv.saturating_sub(hair * 3),
                y.saturating_sub(hair),
                hair,
                hair * 3,
                c,
            );
        }
        _ => {}
    }
}

pub(super) fn fmt_u32(mut v: u32, out: &mut [u8; 10]) -> usize {
    if v == 0 {
        out[0] = b'0';
        return 1;
    }
    let mut tmp = [0u8; 10];
    let mut n = 0;
    while v > 0 && n < 10 {
        tmp[n] = b'0' + (v % 10) as u8;
        v /= 10;
        n += 1;
    }
    for i in 0..n {
        out[i] = tmp[n - 1 - i];
    }
    n
}
