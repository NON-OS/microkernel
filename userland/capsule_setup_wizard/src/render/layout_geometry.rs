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

//! Place the rail, progress marker, content and footer on the canvas.

use nonos_brand::scale::{Scale, BODY_PX, CAPTION_PX, LABEL_PX, TITLE_PX};

use super::rules::{
    FOOTER, FOOT_BAND, GAP, HEADER, LABEL_BAND, LINE, LIST_MAX, MAX_TOP, MIN_TOP, TITLE_BAND,
};
use super::{column, most_body, Layout};
use crate::server::order::PHASE_NAMES;

pub fn layout(width: u32, height: u32) -> Layout {
    let scale = Scale::for_canvas(width, height);
    let unit = scale.units(1).max(1);
    let u = |n: u32| n.saturating_mul(unit);
    let h_units = height / unit;

    // Five unit rows where the tallest screen still fits under the smallest
    // top margin, else four.
    let fits = |row: u32| MIN_TOP + HEADER + most_body(row) + FOOTER <= h_units;
    let row = if fits(5) { 5 } else { 4 };
    let spare = h_units.saturating_sub(HEADER + most_body(row) + FOOTER);
    let top = (h_units / 10).min(spare).clamp(MIN_TOP, MAX_TOP);

    let marker_y = u(top);
    let title_y = marker_y + u(LABEL_BAND + 1);
    let sub_y = title_y + u(TITLE_BAND + 1);
    let body_y = marker_y + u(HEADER);
    let foot_y = height.saturating_sub(u(FOOT_BAND));
    let body_end = foot_y.saturating_sub(u(GAP));

    let panel_w = width * 36 / 100;
    let (col_x, col_w) = column(width, unit);
    let list_w = col_w.min(u(LIST_MAX));

    // The panel block, centred top to bottom: the emblem, the caption and
    // the release under it, then the phases, four units per row where that fits
    // the canvas with six units to spare at each end, else three.
    let emblem_w = (panel_w * 2 / 7).clamp(u(9), u(23));
    let emblem_h = emblem_w * 10 / 9;
    let block = |step: u32| {
        emblem_h + u(4 + LABEL_BAND + 1 + LABEL_BAND + 6) + PHASE_NAMES.len() as u32 * u(step)
    };
    let step = if block(4) + u(2 * MIN_TOP) <= height { 4 } else { 3 };
    let emblem_y = height.saturating_sub(block(step)) / 2;
    let caption_y = emblem_y + emblem_h + u(4);
    let release_y = caption_y + u(LABEL_BAND + 1);
    let steps_y = release_y + u(LABEL_BAND + 6);

    Layout {
        scale,
        width,
        height,
        unit,
        panel_w,
        emblem_x: panel_w.saturating_sub(emblem_w) / 2,
        emblem_y,
        emblem_w,
        caption_y,
        release_y,
        steps_x: panel_w / 6,
        steps_y,
        step_h: u(step),
        col_x,
        marker_y,
        progress_y: marker_y + u(LABEL_BAND),
        title_y,
        sub_y,
        body_y,
        body_end,
        row_h: u(row),
        line_h: u(LINE),
        gap: u(GAP),
        list_w,
        foot_y,
        keys_y: foot_y + u((FOOT_BAND - LABEL_BAND) / 2),
        label_px: scale.font(LABEL_PX),
        caption_px: scale.font(CAPTION_PX),
        body_px: scale.font(BODY_PX),
        title_px: scale.font(TITLE_PX),
    }
}
