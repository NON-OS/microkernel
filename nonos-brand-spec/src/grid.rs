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

//! The spacing grid. Every margin, gap, row and band is a whole number of
//! units. A capsule canvas counts logical pixels of 8 to a unit and scales
//! them by the short side of the canvas; the loader, which draws on the
//! firmware framebuffer at its native size, takes a third of its body text
//! size as the unit, so spacing follows the type at every mode.

/// Logical pixels per unit on a capsule canvas.
pub const UNIT: u32 = 8;

/// Drawing pixels per logical pixel on a canvas `width` by `height`, in
/// quarters, from its short side: 4 is one to one, 5 from 1000, 6 from 1440
/// and 8 from 2160.
pub fn quarters_for(width: u32, height: u32) -> u32 {
    match width.min(height) {
        s if s >= 2160 => 8,
        s if s >= 1440 => 6,
        s if s >= 1000 => 5,
        _ => 4,
    }
}

/// The unit of the loader screens: a third of the body text size, never
/// under 4 pixels.
pub const fn loader_unit(body_px: u32) -> u32 {
    let u = body_px / 3;
    if u < 4 {
        4
    } else {
        u
    }
}

/// The frame grid the loader screens, the films and the site share: twelve
/// columns between margins, hairlines at very low contrast on black, and
/// registration marks in the corners. Lengths are thousandths of the frame
/// width (margins, gutters) or height (marks).
pub mod frame {
    pub const COLUMNS: u32 = 12;
    pub const MARGIN_MILLI: u32 = 40;
    pub const GUTTER_MILLI: u32 = 10;
    /// A column hairline on black: barely there.
    pub const HAIRLINE: u32 = 0xFF0E_0F11;
    /// The arm of a corner registration mark, and its colour.
    pub const MARK_ARM_MILLI: u32 = 16;
    pub const MARK: u32 = 0xFF3A_3B3E;
}
