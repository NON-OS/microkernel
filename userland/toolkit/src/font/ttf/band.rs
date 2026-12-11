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

//! How tall a band holding text must be at the chosen text size.

use super::face::face;
use super::line_metrics::{line_height, line_height_with};
use super::readable::MIN_UI_PX;
use super::text_scale::{scale, ONE};

/// `base`, or `lines` lines of `px` text with `air` around them when that is
/// taller. The usual sizes stay as they are, and text at any chosen size
/// stays inside its band without spending the height of a window on padding.
pub fn band(base: u32, px: f32, lines: u32, air: u32) -> u32 {
    let line = u32::try_from(line_height(px).max(0)).unwrap_or(0);
    base.max(lines.saturating_mul(line).saturating_add(air))
}

/// What the chosen text size adds to one line of `px` text: nothing at the
/// usual size or below. A box laid out for the usual text grows by this and
/// keeps the room it had around the line.
pub fn line_extra(px: f32) -> u32 {
    if scale() <= ONE {
        return 0;
    }
    let usual = match face(false) {
        Some(f) => line_height_with(&f, px.max(MIN_UI_PX)),
        None => px.max(MIN_UI_PX) as i32,
    };
    (line_height(px).max(0) as u32).saturating_sub(usual.max(0) as u32)
}
