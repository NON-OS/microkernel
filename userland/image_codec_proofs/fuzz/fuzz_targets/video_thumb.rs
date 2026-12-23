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

//! Any AVI head and any frame size a header names, through the video
//! player's thumbnail maker (`capsule_video_player/src/catalog/thumb.rs`, as
//! it ships, over the stand-in decoder of `image_codec_proofs`): none
//! panics; a size of no pixels, a side past `MAX_SIDE` or more than
//! `MAX_PIXELS` is refused before anything is allocated for it; and a
//! thumbnail made is the thumbnail's size.

#![no_main]

use image_codec_proofs::video_thumb::thumb::{extract, MAX_PIXELS, MAX_SIDE, THUMB_H, THUMB_W};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&[w0, w1, w2, h0, h1, h2, pick], head)) = data.split_first_chunk::<7>() else {
        return;
    };
    // Sides of 24 bits, or under bit 0 of `pick` of 14, so sizes the player
    // shows come up as often as those it refuses.
    let side = |a: u8, b: u8, c: u8| u32::from_le_bytes([a, b, c, 0]) >> (10 * u32::from(pick & 1));
    let (w, h) = (side(w0, w1, w2), side(h0, h1, h2));
    // Under bit 1 the head opens with a RIFF header and a video chunk.
    let mut avi = head.to_vec();
    if pick & 2 != 0 {
        let n = (head.len() as u32 + 2).to_le_bytes();
        avi = [&b"RIFF\0\0\0\0AVI 00dc"[..], &n, &[0xff, 0xd8], head].concat();
    }
    let fits = w >= 1
        && h >= 1
        && w <= MAX_SIDE
        && h <= MAX_SIDE
        && (w as usize) * (h as usize) <= MAX_PIXELS;
    match extract(&avi, w, h) {
        Some(t) => {
            assert!(fits, "a thumbnail of {w} x {h}");
            assert_eq!(t.len(), (THUMB_W * THUMB_H) as usize, "the thumbnail's size");
        }
        None => assert!(!fits || pick & 2 == 0, "no thumbnail of {w} x {h} with a frame"),
    }
});
