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

//! The bands the shell sets its type in, in drawing pixels: each its logical
//! height at the usual Text size, and its lines with their air when the
//! chosen size draws those taller.

use super::lines::line_h;
use super::scale::px;
use super::sizes::{MENU_PX, TITLE_PX, UI_PX};

/// The height of the menu bar, in logical pixels, at the usual size.
const MENUBAR_H: u32 = 46;
/// The input menu title and note above its rows, and each row.
const INPUT_HEAD_H: u32 = 92;
const INPUT_ROW_H: u32 = 32;

/// `logical`, or `lines` lines of `text_px` and `air` logical pixels when
/// that is taller.
pub fn fit(logical: u32, text_px: f32, lines: u32, air: u32) -> u32 {
    px(logical).max(line_h(text_px).saturating_mul(lines).saturating_add(px(air)))
}

/// The menu bar: its titles, the wordmark and the status cluster, one line
/// of the caption size.
pub fn menubar_h() -> u32 {
    fit(MENUBAR_H, MENU_PX, 1, 12)
}

/// The head of the input menu: the margin, the title, a third of a line and the
/// note, with room under it.
pub fn input_head_h() -> u32 {
    let text = line_h(TITLE_PX) + line_h(UI_PX) * 4 / 3;
    px(INPUT_HEAD_H).max(text + px(20 + 12))
}

/// One input menu row, a button `px(4)` shorter than it.
pub fn input_row_h() -> u32 {
    fit(INPUT_ROW_H, UI_PX, 1, 8)
}
