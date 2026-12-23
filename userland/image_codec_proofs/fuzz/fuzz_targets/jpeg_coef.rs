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

//! Any bytes as a JPEG through the coefficient decoder of
//! `toolkit/src/image/jpeg/coef`, at any shift and any bound on its
//! coefficient bytes, as the browser and the audio player's cover art use
//! it: neither `cost` nor `decode_scaled` panics; a shift past 3 is refused;
//! a picture decoded hands its rows once each, top to bottom, each as wide
//! as the picture; and when `cost` reads its frame, it is the size `cost`
//! gives at that shift, with no more coefficient bytes than the bound.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_toolkit::image::jpeg::coef::{cost, decode_scaled};
use nonos_toolkit::image::types::DecodeError;

fuzz_target!(|data: &[u8]| {
    // The first byte is the op byte of the image_decode seeds, a JPEG being
    // 3: its low bits give the shift, 0 to 4, and its high bit a bound of
    // 1 KiB to 128 KiB in place of 1 MiB.
    let Some((&c, jpeg)) = data.split_first() else { return };
    let shift = u32::from(c) % 5;
    let most = if c & 0x80 != 0 { 1 << (10 + (c >> 4 & 7)) } else { 1 << 20 };
    let cost = cost(jpeg);
    let (mut rows, mut wide) = (0usize, None);
    let got = decode_scaled(jpeg, shift, most, &mut |y, row| {
        assert_eq!(y, rows, "a row out of order");
        rows += 1;
        assert_eq!(*wide.get_or_insert(row.len()), row.len(), "rows of two widths");
    });
    if shift > 3 {
        assert_eq!(got, Err(DecodeError::BadMagic), "a shift of {shift}");
    }
    let Ok((w, h)) = got else { return };
    assert_eq!(rows, h as usize, "every row handed once");
    assert!(h == 0 || wide == Some(w as usize), "rows as wide as the picture");
    // `cost` may refuse what the decoder takes (a stray SOI the decoder
    // skips), which only leaves a caller without the picture; when it reads
    // a frame, it is the picture's.
    let Ok(c) = cost else { return };
    let k = 8 >> shift;
    assert_eq!((w, h), ((c.w * k).div_ceil(8), (c.h * k).div_ceil(8)), "the size at shift {shift}");
    let need = c.coef[shift as usize];
    assert!(need <= most, "{need} coefficient bytes over {most}");
});
