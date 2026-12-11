// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Where the mark tile lands on a frame.

/// Where the tile lands: its top left in frame pixels, and tile pixels per
/// frame pixel.
pub struct Place {
    pub x0: f32,
    pub y0: f32,
    pub scale: f32,
}

impl Place {
    /// A tile `size` square on a frame `w` by `h`: SPAN of the height,
    /// centred, risen into place as far as `assembled` (0 to 1).
    pub fn for_frame(w: u32, h: u32, size: u32, assembled: f32) -> Place {
        let side = crate::pack_span::SPAN * h as f32;
        let rise = (1.0 - assembled) * 0.35 * crate::scene::FOCAL / 3.9 * h as f32 * 0.5;
        Place {
            x0: w as f32 * 0.5 - side * 0.5,
            y0: h as f32 * 0.5 - side * 0.5 + rise,
            scale: size as f32 / side,
        }
    }
}
