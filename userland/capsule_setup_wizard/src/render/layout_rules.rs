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

//! Setup spacing rules, independent of the drawing surfaces.

/// The most any screen puts under its title: list rows, lines of body text,
/// and gaps between those blocks. The Apps step with every optional app
/// present has the most (8 rows; "Required", its 3 lines and the 3 lines on
/// what off means; 2 gaps). Every other screen needs less; the layout proofs
/// check them screen by screen.
pub const MOST_ROWS: u32 = 8;
pub const MOST_LINES: u32 = 7;
pub const MOST_GAPS: u32 = 2;

/// Column offsets in spacing units for apps, review answers and Qwen tiers.
pub const APPS_PURPOSE_AT: u32 = 28;
pub const REVIEW_VALUE_AT: u32 = 15;
pub const QWEN_CELLS: [u32; 3] = [3, 25, 35];
/// Lines under the Qwen list at most: the line saying which rows show, the
/// one saying how many tiers need more memory, the two on memory, and the
/// four on where the model comes from.
pub const QWEN_AFTER_LINES: u32 = 8;
/// Column offsets for the keep switch, wallpaper name and desktop selection.
pub const WALL_CELLS: [u32; 3] = [3, 11, 36];
/// Lines under the wallpaper list at most: which rows show, how many are
/// kept, and the two on what keeping means.
pub const WALL_AFTER_LINES: u32 = 4;

/// Spaces in units. A label band holds one line of mono capitals, a title
/// band one title line, a body line one line of body text.
pub(super) const LABEL_BAND: u32 = 2;
pub(super) const TITLE_BAND: u32 = 6;
pub const LINE: u32 = 3;
pub const GAP: u32 = 2;
pub(super) const FOOT_BAND: u32 = 8;
/// Vertical space for the marker, progress bar, title and subtitle.
pub(super) const HEADER: u32 = LABEL_BAND + 1 + TITLE_BAND + 1 + LINE + 3;
/// From the bottom of the content to the bottom of the canvas.
pub(super) const FOOTER: u32 = GAP + FOOT_BAND;
pub(super) const MIN_TOP: u32 = 6;
pub(super) const MAX_TOP: u32 = 16;
/// The widest the content column grows, and a list in it.
const COLUMN_MAX: u32 = 100;
pub(super) const LIST_MAX: u32 = 70;
const MARGIN: u32 = 8;

/// Content height of the tallest screen with list rows of `row` units.
pub fn most_body(row: u32) -> u32 {
    MOST_ROWS * row + MOST_LINES * LINE + MOST_GAPS * GAP
}

/// The content column beside the panel, as (left edge, width): as wide as
/// text reads well, centred in the space right of the panel, with at least a
/// margin of eight units on either side.
pub fn column(width: u32, unit: u32) -> (u32, u32) {
    let panel_w = width * 36 / 100;
    let pane = width.saturating_sub(panel_w);
    let col_w = (COLUMN_MAX * unit).min(pane.saturating_sub(2 * MARGIN * unit));
    let col_x = panel_w + (pane.saturating_sub(col_w) / 2).max(MARGIN * unit);
    (col_x, col_w)
}

/// First row and visible count when `room` rows fit, keeping `sel` visible.
pub fn window(rows: u32, room: u32, sel: u32) -> (u32, u32) {
    let shown = rows.min(room.max(1));
    let sel = sel.min(rows.saturating_sub(1));
    let first = sel.saturating_sub(shown / 2).min(rows - shown);
    (first, shown)
}
