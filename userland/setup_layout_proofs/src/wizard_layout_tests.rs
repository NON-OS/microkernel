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

//! Check setup regions and spacing on every supported canvas.

use crate::displays::{canvases, Canvas};
use crate::server::order::PHASE_NAMES;
use crate::wizard_layout::{column, layout, Layout};
use crate::{line_h, Face};

fn each() -> Vec<(Canvas, Layout)> {
    canvases().into_iter().map(|c| (c, layout(c.width, c.height))).collect()
}

#[test]
fn every_region_lies_on_the_canvas_in_order() {
    for (c, l) in each() {
        let at = format!("{}x{}", c.width, c.height);
        let u = l.unit;
        let (col_x, col_w) = column(c.width, u);
        assert_eq!(col_x, l.col_x, "{at}");
        assert!(l.panel_w + 8 * u <= col_x, "{at}: the column clears the panel");
        assert!(col_x + col_w + 8 * u <= c.width, "{at}: the column keeps its right margin");
        assert!(l.list_w <= col_w, "{at}: lists stay in the column");

        let glow = (l.emblem_w / 24).max(3);
        assert!(l.emblem_x >= glow && l.emblem_y >= glow, "{at}: the emblem's glow is on screen");
        assert!(l.emblem_x + l.emblem_w + glow <= l.panel_w, "{at}: the emblem is in the panel");
        assert!(l.emblem_y + l.emblem_w * 10 / 9 + glow <= l.caption_y, "{at}");
        let label = line_h(Face::Mono, l.label_px);
        assert!(l.caption_y + label <= l.release_y, "{at}: caption over the release");
        assert!(l.release_y + label <= l.steps_y, "{at}: release over the steps");
        assert!(l.step_h >= line_h(Face::Mono, l.caption_px), "{at}: a phase row holds its name");
        assert!(
            l.steps_y + PHASE_NAMES.len() as u32 * l.step_h <= c.height,
            "{at}: the last step is on screen"
        );
        assert!(l.steps_x >= 2 * u, "{at}: the current step's bar is on screen");

        let caption = line_h(Face::Mono, l.caption_px);
        assert!(l.marker_y >= 6 * u, "{at}");
        assert!(l.marker_y + caption <= l.progress_y, "{at}: marker over the bar");
        assert!(l.progress_y + l.scale.px(2).max(1) <= l.title_y, "{at}: bar over the title");
        assert!(l.title_y + line_h(Face::Headline, l.title_px) <= l.sub_y, "{at}: title");
        assert!(l.sub_y + line_h(Face::Body, l.body_px) <= l.body_y, "{at}: subtitle");
        assert!(l.body_y < l.body_end && l.body_end < l.foot_y, "{at}");
        assert!(l.keys_y + caption <= c.height, "{at}: the keys are on screen");
        assert!(l.foot_y < l.keys_y, "{at}: the keys sit under their rule");
        assert!(line_h(Face::Body, l.body_px) <= l.line_h, "{at}: a body line fits its step");
    }
}

#[test]
fn every_space_is_a_whole_number_of_units() {
    for (c, l) in each() {
        let u = l.unit;
        for (name, v) in [
            ("marker", l.marker_y),
            ("title", l.title_y),
            ("subtitle", l.sub_y),
            ("content", l.body_y),
            ("row", l.row_h),
            ("line", l.line_h),
            ("gap", l.gap),
            ("step", l.step_h),
            ("list", l.list_w),
            ("from the bottom to the keys' rule", c.height - l.foot_y),
        ] {
            assert_eq!(v % u, 0, "{}x{}: {name} is {v}, not a multiple of {u}", c.width, c.height);
        }
    }
}

/// Rows grow to five units only where the tallest screen still fits.
#[test]
fn rows_are_five_units_where_there_is_room_and_four_where_not() {
    let want = [
        ((1366, 768), 4),
        ((1440, 900), 5),
        ((1920, 1080), 5),
        ((1280, 720), 4),
        ((1280, 800), 5),
        ((2560, 1440), 5),
        ((2560, 1600), 5),
        ((3840, 2160), 5),
    ];
    for ((w, h), units) in want {
        let l = layout(w, h);
        assert_eq!(l.row_h, units * l.unit, "{w}x{h}");
    }
}

#[test]
fn a_taller_canvas_gives_the_title_more_room_above() {
    let small = layout(1280, 720);
    let large = layout(1920, 1080);
    assert!(large.marker_y > small.marker_y);
    assert!(large.body_end - large.body_y > small.body_end - small.body_y);
}

#[test]
fn the_phase_rail_is_centred() {
    for (c, l) in each() {
        let count = PHASE_NAMES.len() as u32;
        let last = l.steps_y + (count - 1) * l.step_h;
        let label = line_h(Face::Mono, l.caption_px);
        assert!(last + label <= c.height);
        let below = c.height - (l.steps_y + count * l.step_h);
        assert!(below.abs_diff(l.emblem_y) <= 1);
    }
}
