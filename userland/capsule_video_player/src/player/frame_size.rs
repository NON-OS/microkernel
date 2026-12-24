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

//! The frames the player gives a buffer to: the size a film's header states
//! is held to these before a pixel is allocated for it.

/// The widest or tallest frame the player plays, as for a thumbnail.
pub const MAX_SIDE: u32 = 8192;
/// The most pixels a frame may hold, a 4K UHD frame's, as for a thumbnail.
pub const MAX_PIXELS: usize = 3840 * 2160;

/// The pixels of a `w` by `h` frame, or None for a frame of no pixels or one
/// past the bounds.
pub fn pixels(w: u32, h: u32) -> Option<usize> {
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return None;
    }
    (w as usize).checked_mul(h as usize).filter(|&p| p <= MAX_PIXELS)
}
