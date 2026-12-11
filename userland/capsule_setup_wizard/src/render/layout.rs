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

//! Setup canvas geometry shared by the renderer and layout proofs.

use nonos_brand::scale::Scale;

#[path = "layout_geometry.rs"]
mod geometry;
#[path = "layout_rules.rs"]
mod rules;

pub use geometry::layout;
pub use rules::{
    column, most_body, window, APPS_PURPOSE_AT, QWEN_AFTER_LINES, QWEN_CELLS, REVIEW_VALUE_AT,
    WALL_AFTER_LINES, WALL_CELLS,
};

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub scale: Scale,
    pub width: u32,
    pub height: u32,
    /// One spacing unit on this canvas.
    pub unit: u32,

    /// The brand panel on the left, and the rule at its right edge.
    pub panel_w: u32,
    pub emblem_x: u32,
    pub emblem_y: u32,
    pub emblem_w: u32,
    pub caption_y: u32,
    pub release_y: u32,
    pub steps_x: u32,
    pub steps_y: u32,
    pub step_h: u32,

    /// The screen: a column beside the panel, `column` wide.
    pub col_x: u32,
    pub marker_y: u32,
    /// Top pixel of the progress bar below the phase marker.
    pub progress_y: u32,
    pub title_y: u32,
    pub sub_y: u32,
    /// The content of the screen runs from here to `body_end`.
    pub body_y: u32,
    pub body_end: u32,
    pub row_h: u32,
    pub line_h: u32,
    pub gap: u32,
    pub list_w: u32,
    /// The rule over the keys, and the top of the keys' line.
    pub foot_y: u32,
    pub keys_y: u32,

    pub label_px: f32,
    pub caption_px: f32,
    pub body_px: f32,
    pub title_px: f32,
}

impl Layout {
    /// How many rows one body line high fit in the content of the screen when
    /// `lines` body lines and `gaps` gaps follow them.
    pub fn line_rows(&self, lines: u32, gaps: u32) -> u32 {
        let room = self.body_end.saturating_sub(self.body_y);
        let after = lines.saturating_mul(self.line_h).saturating_add(gaps.saturating_mul(self.gap));
        room.saturating_sub(after) / self.line_h.max(1)
    }
}
