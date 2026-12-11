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

//! Where every non-Browse list puts its rows and lines, apart from the
//! painter, so a proof reads the same geometry the painter does.

use nonos_toolkit::font::ttf::{band, line_height};

use super::{font, px};

// Shared line metrics for every non-Browse surface, so Recents, Search and Tags
// stack identically and a section label always advances by the same amount.
const LIST_ROW_H: u32 = 48;
const LABEL_ADV: u32 = 28;
pub const ROW_ICON: u32 = 20;
pub const TEXT_GAP: u32 = 16;
const TITLE_DY: u32 = 4;
const SUB_DY: u32 = 26;

// The two em sizes the text lines of a row are drawn at, and the line box between
// them. The toolkit clamps draw and measure alike, so anything measuring against
// these gets the same advance the painter did.
pub const TITLE_PX: f32 = 18.0;
pub const SUB_PX: f32 = 14.0;
/// A the size of section label.
pub const LABEL_PX: f32 = 13.0;

/// The line box between a row title and its sub line: the usual one, or
/// the line of the title when the chosen text size draws it taller.
pub fn line_box() -> u32 {
    px(SUB_DY - TITLE_DY).max(line_height(font(TITLE_PX)).max(0) as u32)
}

/// Where `screen_row` puts its text: the shared left edge, the top y of the title,
//those of / and the sub line. Anything drawn under those glyphs -- a search match band
/// -- measures from here rather than restating the offsets.
pub fn row_text(x: u32, y: u32) -> (u32, u32, u32) {
    (x + px(ROW_ICON + TEXT_GAP), y + px(TITLE_DY), y + px(TITLE_DY) + line_box())
}

/// A row height and the advance of a section label at the display scale in force.
/// Each grows with the chosen text size to hold what it draws.
pub fn list_row_h() -> u32 {
    let sub = line_height(font(SUB_PX)).max(0) as u32;
    px(LIST_ROW_H).max(px(TITLE_DY) + line_box() + sub + px(4))
}

pub fn label_adv() -> u32 {
    band(px(LABEL_ADV), font(LABEL_PX), 1, px(8))
}
