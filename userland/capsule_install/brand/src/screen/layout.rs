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

//! Where everything on a screen goes, from the size of the canvas alone.

#[path = "layout_geometry.rs"]
mod geometry;
#[path = "layout_rules.rs"]
mod rules;

pub use geometry::{layout, window_layout};
pub use rules::window;

/// Where every part of a screen lies, in canvas pixels.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    /// Pixels a length of `NOTCH` takes on this canvas: every length below
    /// is one drawn for a canvas `NOTCH` high, scaled by it.
    pub notch: u32,

    /// The left margin: the logo, the rail and the keys.
    pub edge: u32,
    pub logo_y: u32,
    pub logo_h: u32,
    pub rail_y: u32,
    pub rail_step: u32,

    /// The screen: a column beside the rail, `col_w` wide.
    pub col_x: u32,
    pub col_w: u32,
    pub title_y: u32,
    pub sub_y: u32,
    /// The content of the screen runs from here to `body_end`.
    pub body_y: u32,
    pub body_end: u32,
    /// How far the selected bar reaches past the column on either side.
    pub reach: u32,
    /// A row, and one of a long list.
    pub row_h: u32,
    pub tight_h: u32,
    /// The space over and under what the selected bar holds.
    pub pad: u32,
    pub line_h: u32,
    pub hint_h: u32,
    pub gap: u32,
    pub hair: u32,
    pub keys_y: u32,

    pub rail_px: f32,
    pub title_px: f32,
    pub body_px: f32,
    pub hint_px: f32,
}

impl Layout {
    /// `v` pixels of a canvas `NOTCH` high, on this one.
    pub fn px(&self, v: u32) -> u32 {
        rules::scaled(v, self.notch)
    }
}
