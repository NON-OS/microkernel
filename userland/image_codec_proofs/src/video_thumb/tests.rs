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

//! A thumbnail from a header's size: one the player can show is made, and
//! one of no pixels or past the bounds is refused before it is allocated.

use super::thumb::{extract, MAX_PIXELS, MAX_SIDE, THUMB_H, THUMB_W};

/// An AVI head holding one video chunk with a JPEG start.
fn head() -> Vec<u8> {
    let mut h = b"RIFF\0\0\0\0AVI ".to_vec();
    h.extend_from_slice(b"00dc");
    h.extend_from_slice(&4u32.to_le_bytes());
    h.extend_from_slice(&[0xff, 0xd8, 0xff, 0xd9]);
    h
}

#[test]
fn a_frame_the_player_can_show_is_thumbnailed() {
    for (w, h) in [(384, 216), (1, 1), (MAX_SIDE, 1), (3840, 2160)] {
        let t = extract(&head(), w, h).expect("a thumbnail");
        assert_eq!(t.len(), (THUMB_W * THUMB_H) as usize, "{w} x {h}");
    }
}

#[test]
fn a_size_of_no_pixels_or_past_the_bounds_is_refused() {
    let past = (MAX_PIXELS / 4096 + 1) as u32;
    for (w, h) in [(0, 216), (384, 0), (MAX_SIDE + 1, 1), (4096, past), (u32::MAX, u32::MAX)] {
        assert!(extract(&head(), w, h).is_none(), "{w} x {h}");
    }
}
