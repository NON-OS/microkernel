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

//! How tall the player takes a line of text to be, at the chosen text size.

use nonos_toolkit::font::ttf::text_scale;

/// A line of `px` text, and its capitals' height, at the chosen text size:
/// the toolkit draws every string through that factor, so a box measured
/// here holds what is drawn in it.
pub fn line_h(px: f32) -> i32 {
    (text_scale::apply(px) * 1.45) as i32
}

pub fn cap_h(px: f32) -> i32 {
    (text_scale::apply(px) * 0.72) as i32
}

/// What the chosen text size adds to a line of `px` text, and to its
/// capitals: a box sized at the usual text grows by exactly this, keeping the
/// room it had around the text.
pub fn line_extra(px: f32) -> i32 {
    line_h(px) - (px * 1.45) as i32
}

pub fn cap_extra(px: f32) -> i32 {
    cap_h(px) - (px * 0.72) as i32
}
