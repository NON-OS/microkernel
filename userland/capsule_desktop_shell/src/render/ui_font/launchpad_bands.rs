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

//! The bands of the Launchpad, in drawing pixels: its title line, search field
//! and grid each where it is at the usual Text size, moved down when the
//! chosen size makes what is above taller, and a cell tall enough for its
//! tile and name.

use super::bands::fit;
use super::lines::line_h;
use super::scale::px;
use super::sizes::{TITLE_PX, UI_PX};

/// The Launchpad title line, search field, tiles and grid, in logical
/// pixels at the usual size, from the top of the screen.
const LAUNCHPAD_TITLE_Y: u32 = 56;
const LAUNCHPAD_SEARCH_Y: u32 = 96;
const LAUNCHPAD_SEARCH_H: u32 = 36;
const LAUNCHPAD_GRID_TOP: u32 = 168;
const LAUNCHPAD_TILE: u32 = 72;
const LAUNCHPAD_LABEL_GAP: u32 = 8;
const LAUNCHPAD_CELL_H: u32 = 108;

/// Where the title line of the Launchpad starts.
pub fn launchpad_title_y() -> u32 {
    px(LAUNCHPAD_TITLE_Y)
}

/// Where its search field starts: under the title line, with room.
pub fn launchpad_search_y() -> u32 {
    px(LAUNCHPAD_SEARCH_Y).max(launchpad_title_y() + line_h(TITLE_PX) + px(12))
}

/// The search field: one body line with room above and below.
pub fn launchpad_search_h() -> u32 {
    fit(LAUNCHPAD_SEARCH_H, UI_PX, 1, 8)
}

/// Where the grid starts: under the search field, with room.
pub fn launchpad_grid_top() -> u32 {
    px(LAUNCHPAD_GRID_TOP).max(launchpad_search_y() + launchpad_search_h() + px(36))
}

/// The tile side, and the gap between it and its name.
pub fn launchpad_tile() -> (u32, u32) {
    (px(LAUNCHPAD_TILE), px(LAUNCHPAD_LABEL_GAP))
}

/// A cell: the tile, the gap and the line of the name under it.
pub fn launchpad_cell_h() -> u32 {
    let label = nonos_toolkit::widgets::Label::new("").size().1;
    px(LAUNCHPAD_CELL_H).max(px(LAUNCHPAD_TILE + LAUNCHPAD_LABEL_GAP) + label + px(8))
}
