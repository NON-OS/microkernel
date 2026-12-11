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

/// The frame grid the loader screens, the films and the site share, as
/// pixels at 1080 lines that scale with the height (`at`): twelve equal
/// columns between the margins, divided by hairlines with no gutter,
/// registration crosses at the corners of the margin frame, and one
/// telemetry row. Every line on the frame is one hairline weight.
pub mod frame {
    /// The height every length below is given at.
    pub const REFERENCE_H: u32 = 1080;
    pub const COLUMNS: u32 = 12;
    /// The outer margin on all four sides.
    pub const MARGIN: u32 = 48;
    /// The baseline unit.
    pub const BASELINE: u32 = 10;
    /// Every line: 1 px of white at 6% on black.
    pub const HAIRLINE: u32 = 1;
    pub const HAIRLINE_PERCENT: u32 = 6;
    /// A registration cross, 12 px across, 1 px, white at 25%.
    pub const MARK_ARM: u32 = 12;
    pub const MARK_PERCENT: u32 = 25;
    /// The telemetry row: JetBrains Mono in capitals, 15 px, tracked
    /// 0.18 em, white at 35%, its baseline 18 px above the bottom margin.
    pub const TELEMETRY_PX: u32 = 15;
    pub const TELEMETRY_TRACKING_MILLI: u32 = 180;
    pub const TELEMETRY_PERCENT: u32 = 35;
    pub const TELEMETRY_RISE: u32 = 18;

    /// A length given at 1080 lines, on a frame `h` lines tall.
    pub const fn at(px: u32, h: u32) -> u32 {
        (px * h + REFERENCE_H / 2) / REFERENCE_H
    }

    /// White at `percent` over black, as opaque ARGB.
    pub const fn white(percent: u32) -> u32 {
        let v = percent * 255 / 100;
        0xFF00_0000 | v << 16 | v << 8 | v
    }

    /// The x of column edge `i`, 0 to COLUMNS, on a frame `w` by `h`.
    pub const fn edge(i: u32, w: u32, h: u32) -> u32 {
        let m = at(MARGIN, h);
        m + (w - 2 * m) * i / COLUMNS
    }
}
