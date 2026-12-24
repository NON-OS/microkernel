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

//! The live layout numbers, stashed in state each paint, and the listing's
//! `Pane` read back from them.

use nonos_toolkit::widgets::text;

use super::layout::{content_w, font, metrics, px, ROW_NAME_PX};
use super::list_cols::keep_names;
use super::paint_row::TAG_GAP;
use super::paint_row_tile::name_dx;
use super::pane::Pane;
use super::state::{State, ViewKind};

/// Recompute the geometry for the active view from the current window height
/// and stash it in state, so scroll clamping and click hit-testing use the same
/// numbers paint drew.
pub fn measure(state: &mut State, win_h: u32) {
    let m = metrics();
    match state.view {
        ViewKind::List => {
            state.row_top = m.first_row_y;
            state.row_h = m.row_h;
            let avail = win_h.saturating_sub(m.first_row_y + m.footer_h);
            state.view_rows = (avail / m.row_h).max(1) as usize;
            keep_names(name_need(state));
        }
        ViewKind::Grid => {
            state.grid_cols = (content_w(state.win_w) / m.grid_cell_w).max(1);
            let avail = win_h.saturating_sub(m.grid_top + m.footer_h);
            let rows = (avail / m.grid_cell_h).max(1);
            state.view_rows = (rows * state.grid_cols) as usize;
        }
    }
}

/// The name column the widest name of the listing needs, set as a row sets
/// it: past its tile, and clear of the tags beside it.
fn name_need(state: &State) -> u32 {
    let name_px = font(ROW_NAME_PX);
    let names = state.entries.iter().map(|e| text::width(e.label.trim_end_matches('/'), name_px));
    name_dx() + names.max().unwrap_or(0) + px(TAG_GAP)
}

/// The listing as the painters lay it out at the size last painted.
pub fn pane(state: &State) -> Pane {
    Pane {
        win_w: state.win_w,
        win_h: state.win_h,
        grid: state.view == ViewKind::Grid,
        len: state.entries.len(),
        scroll: state.scroll,
        row_top: state.row_top,
        row_h: state.row_h,
        view_rows: state.view_rows,
        grid_cols: state.grid_cols,
    }
}
