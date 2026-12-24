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

//! The frame a film's header asks for is held to the player's bounds before
//! a buffer is reserved for it.

use super::frame_size::{pixels, MAX_PIXELS, MAX_SIDE};
use super::thumb;

#[test]
fn the_sizes_films_come_in_are_given_their_pixels() {
    assert_eq!(pixels(640, 480), Some(640 * 480));
    assert_eq!(pixels(1920, 1080), Some(1920 * 1080));
    assert_eq!(pixels(3840, 2160), Some(MAX_PIXELS));
    assert_eq!(pixels(1, 1), Some(1));
}

#[test]
fn a_frame_of_no_pixels_is_refused() {
    assert_eq!(pixels(0, 480), None);
    assert_eq!(pixels(640, 0), None);
}

#[test]
fn a_header_asking_for_a_huge_frame_is_refused() {
    // 60000 by 60000 once asked the heap for about fourteen gigabytes.
    assert_eq!(pixels(60_000, 60_000), None);
    assert_eq!(pixels(u32::MAX, u32::MAX), None);
    assert_eq!(pixels(MAX_SIDE + 1, 1), None);
    assert_eq!(pixels(1, MAX_SIDE + 1), None);
    assert_eq!(pixels(4096, 4096), None);
}

#[test]
fn playback_and_thumbnails_hold_frames_to_one_bound() {
    assert_eq!(MAX_SIDE, thumb::MAX_SIDE);
    assert_eq!(MAX_PIXELS, thumb::MAX_PIXELS);
}
