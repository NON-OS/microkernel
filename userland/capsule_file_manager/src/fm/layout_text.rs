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

//! The text sizes the fixed bands of the window hold, and where a second line
//! sits under a first, so each band grows with the chosen text size and the
//! usual sizes stay as they are.

use nonos_toolkit::font::ttf::{band, line_height, text_scale};

use super::{font, px};

// The text each band holds: a list row name and the location under it,
// the footer line, a sidebar label, and a grid card name and meta line
// under its glyph.
pub const ROW_NAME_PX: f32 = 17.0;
pub const ROW_SUB_PX: f32 = 14.0;
pub const FOOT_PX: f32 = 14.0;
pub const SIDE_LABEL_PX: f32 = 18.0;
pub const GRID_NAME_PX: f32 = 14.0;
pub const GRID_META_PX: f32 = 13.0;
pub const GRID_GLYPH: u32 = 44;
pub const GRID_GLYPH_DY: u32 = 10;
/// Where the location line of a row starts below the top of the row, and a card
/// meta line below its glyph, at the usual text size.
const ROW_SUB_DY: u32 = 22;
const GRID_META_DY: u32 = 26;
// The journal of Home rows, stacked tighter than the full-screen lists so the
// category and storage rows keep their band at the default window size.
pub const HOME_TITLE_PX: f32 = 15.0;
pub const HOME_SUB_PX: f32 = 13.0;
const HOME_ROW_H: u32 = 44;
const HOME_SUB_DY: u32 = 22;
// The info panel label and value lines.
pub const KV_PX: f32 = 14.0;
const KV_ADV: u32 = 27;

/// Where the location line of a list row starts below the top of the row: under the
/// name, however large the chosen text size draws it.
pub fn row_sub_dy() -> u32 {
    px(ROW_SUB_DY).max(px(1) + line(ROW_NAME_PX))
}

/// Where the meta line of a grid card starts below its glyph: under the name.
pub fn grid_meta_dy() -> u32 {
    px(GRID_META_DY).max(px(4) + line(GRID_NAME_PX) + px(2))
}

fn line(size: f32) -> u32 {
    line_height(font(size)).max(0) as u32
}

/// A list row: `base`, or its name and location and a little air.
pub fn row_h(base: u32) -> u32 {
    base.max(row_sub_dy() + line(ROW_SUB_PX) + px(4))
}

/// The footer: `base`, or its line with the air above and below it.
pub fn footer_h(base: u32) -> u32 {
    band(base, font(FOOT_PX), 1, px(16))
}

/// A sidebar row: `base`, or its label and the pill inset and air.
pub fn side_row_h(base: u32) -> u32 {
    band(base, font(SIDE_LABEL_PX), 1, px(10))
}

/// A grid card's width: `base`, grown by as much as the chosen text size
/// grows the name under the glyph, so the names that fit a card at the usual
/// size fit it at every size, over fewer columns.
pub fn grid_cell_w(base: u32) -> u32 {
    let grow = u64::from(text_scale::scale().max(text_scale::ONE));
    (u64::from(base) * grow / u64::from(text_scale::ONE)) as u32
}

/// A grid card: `base`, or its glyph, name, meta line and air.
pub fn grid_cell_h(base: u32) -> u32 {
    base.max(px(GRID_GLYPH_DY + GRID_GLYPH) + grid_meta_dy() + line(GRID_META_PX) + px(8))
}

/// Where the sub line of a home row starts: under its title.
pub fn home_sub_dy() -> u32 {
    px(HOME_SUB_DY).max(px(1) + line(HOME_TITLE_PX))
}

/// A home row: `base`, or its two lines and a little air.
pub fn home_row_h() -> u32 {
    px(HOME_ROW_H).max(home_sub_dy() + line(HOME_SUB_PX) + px(4))
}

/// The advance of a label and value line: the usual one, or the line and a little
/// air when the chosen text size draws it taller.
pub fn kv_adv() -> u32 {
    band(px(KV_ADV), font(KV_PX), 1, px(6))
}
