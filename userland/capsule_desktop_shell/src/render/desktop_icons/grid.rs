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

//! The desktop's grid as its names need it: columns as wide as the widest
//! piece of any name (label.rs), from the cell's own width up to `WIDEST`
//! times it, and rows as tall as the most lines any name takes, so every name
//! reads whole at every Text size, in high contrast as in any theme.

use super::label::{pieces, ranges, MAX_LINES};
use super::metrics::{cell_h, cell_w, icon};
use super::pill::{pill_pad, pill_vpad};
use crate::render::measure_aa::measure_aa;
use crate::render::ui_font::{line_h, px, LABEL_PX, META_PX};
use crate::state::Context;

/// The widest a column grows, in cell widths.
const WIDEST: u32 = 3;
/// The gap between an entry's mark and its name, logical pixels.
pub(super) const GLYPH_GAP_LOGICAL: u32 = 7;
/// Room kept under an entry, between its tile and the next mark.
const UNDER_LOGICAL: u32 = 10;

/// The room a name's lines have in a column `cw` wide.
pub(super) fn room(cw: u32) -> u32 {
    cw.saturating_sub(pill_pad() * 2)
}

pub(super) fn label_w(text: &str) -> u32 {
    measure_aa(text, LABEL_PX)
}

/// The cell's width and height for the names on the desk now.
pub(super) fn cell(ctx: &Context) -> (u32, u32) {
    let piece = ctx
        .desktop_items
        .iter()
        .flat_map(|item| pieces(&item.name).map(|(s, e)| label_w(item.name[s..e].trim_end())))
        .max()
        .unwrap_or(0);
    let w = (piece + pill_pad() * 2).clamp(cell_w(), cell_w() * WIDEST);
    let most = ctx
        .desktop_items
        .iter()
        .map(|item| ranges(&item.name, room(w)).len().min(MAX_LINES))
        .max()
        .unwrap_or(1)
        .max(1) as u32;
    let tall = icon() + px(GLYPH_GAP_LOGICAL) + most * line_h(LABEL_PX) + line_h(META_PX);
    let h = (tall + pill_vpad() * 2 + px(UNDER_LOGICAL)).max(cell_h());
    (w, h)
}
