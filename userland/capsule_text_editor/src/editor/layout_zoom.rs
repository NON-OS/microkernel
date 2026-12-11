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

//! The zoom of the code pane: its body and gutter sizes and its line height.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::line_height as ttf_line;

use super::{MAX_SCALE, MIN_SCALE};

// Body size for a zoom level in logical px: 11 + 2*scale, the terminal
// curve (scale 2 = 15px); line height and gutter track it, and the line is
// never shorter than the body text drawn at the chosen text size.
pub fn zoom_px(scale: u32) -> u32 {
    11 + scale.clamp(MIN_SCALE, MAX_SCALE) * 2
}

pub fn body_px(zoom: u32) -> f32 {
    scale().font(zoom_px(zoom) as f32)
}

pub fn gutter_px(zoom: u32) -> f32 {
    scale().font((zoom_px(zoom) as f32 - 2.0).max(9.0))
}

pub fn line_height(zoom: u32) -> u32 {
    scale().px(zoom_px(zoom) + 7).max(ttf_line(body_px(zoom)).max(0) as u32)
}
