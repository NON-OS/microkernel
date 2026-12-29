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

extern crate alloc;

use alloc::vec::Vec;

use nonos_app_skeleton::measure_ttf;
use nonos_toolkit::icons::IconId;

use super::header_slots::strip;
use super::layout::px;
use super::sel_geom::{SelBand, GAP, PAD};
use super::sel_model::{worded, SelAction, ACTIONS};

/// One action's box inside the band.
pub struct SelSlot {
    pub x: u32,
    pub w: u32,
    /// The row it stands in, 0 the top one.
    pub row: u32,
    pub action: SelAction,
    pub icon: IconId,
    pub label: &'static str,
    /// Drawn with its words: every action when the band has room, and the
    /// two that keep or remove a file's kept copy always.
    pub labelled: bool,
}

/// A labelled pill's width: the same padding `action` draws with, around the
/// label measured off the free function -- so the hit-test, which has no
/// PaintBuffer, sizes every pill exactly as the painter did.
pub fn labelled_w(label: &str) -> u32 {
    let s = strip();
    s.icon_pad * 2 + s.glyph + s.glyph_gap + measure_ttf(label, s.px).max(0) as u32
}

/// Every action's box, laid out left to right in one pass, so a click resolves
/// against exactly the pill that was drawn.
pub fn slots(b: &SelBand) -> Vec<SelSlot> {
    laid(b.x, b.w, b.labelled)
}

/// The boxes of a band from `band_x`, `band_w` wide: an action that would
/// reach past the band's padding starts the next row.
pub fn laid(band_x: u32, band_w: u32, all: bool) -> Vec<SelSlot> {
    let mut out = Vec::new();
    let (first, gap) = (band_x + px(PAD), px(GAP));
    let end = (band_x + band_w).saturating_sub(px(PAD));
    let (mut x, mut row) = (first, 0);
    for (action, icon, label) in ACTIONS {
        let labelled = all || worded(action);
        let w = if labelled { labelled_w(label) } else { strip().icon_btn };
        if x > first && x + w > end {
            (x, row) = (first, row + 1);
        }
        out.push(SelSlot { x, w, row, action, icon, label, labelled });
        x += w + gap;
    }
    out
}
