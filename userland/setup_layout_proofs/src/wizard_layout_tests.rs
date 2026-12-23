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
use crate::wizard_layout::{layout, window, Layout};
use crate::{line_h, Face};

fn each() -> Vec<(Canvas, Layout)> {
    canvases().into_iter().map(|c| (c, layout(c.width, c.height))).collect()
}

#[test]
fn every_region_lies_on_the_canvas_in_order() {
    for (c, l) in each() {
        let at = format!("{}x{}", c.width, c.height);
        assert!(l.logo_y + l.logo_h < l.title_y, "{at}: the logo is over the title");
        assert!(l.logo_y + l.logo_h < l.rail_y, "{at}: the logo is over the phases");
        let rail_end = l.rail_y + PHASE_NAMES.len() as u32 * l.rail_step;
        assert!(rail_end < l.body_end, "{at}: the phases end above the keys");
        assert!(l.rail_step >= line_h(Face::Body, l.rail_px), "{at}: a phase holds its name");
        assert!(l.edge < l.col_x - l.reach, "{at}: the bar clears the rail");
        assert!(l.col_x + l.col_w + l.reach < c.width, "{at}: the bar is on the canvas");
        assert!(l.title_y + line_h(Face::Headline, l.title_px) <= l.sub_y + l.px(6), "{at}: title");
        assert!(l.sub_y + line_h(Face::Body, l.body_px) <= l.body_y, "{at}: subtitle");
        assert!(l.body_y < l.body_end && l.body_end < l.keys_y, "{at}");
        assert!(l.keys_y + line_h(Face::Body, l.hint_px) + l.px(20) <= c.height, "{at}: the keys");
    }
}

/// One proportion on every canvas: each length is the one drawn for a
/// canvas 1080 high, scaled, to the nearest pixel.
#[test]
fn every_length_keeps_its_proportion() {
    let full = layout(1920, 1080);
    let lengths = |l: &Layout| {
        [l.edge, l.logo_h, l.rail_step, l.col_x, l.col_w, l.reach, l.row_h, l.tight_h, l.gap]
    };
    for (c, l) in each() {
        for (v, base) in lengths(&l).into_iter().zip(lengths(&full)) {
            let want = f64::from(base) * f64::from(l.notch) / 1080.0;
            let at = format!("{}x{}", c.width, c.height);
            assert!((f64::from(v) - want).abs() <= 0.5, "{at}: {v} for {want}");
        }
    }
}

#[test]
fn a_row_holds_its_line_with_space_to_spare() {
    for (c, l) in each() {
        let line = line_h(Face::Headline, l.body_px);
        let at = format!("{}x{}", c.width, c.height);
        assert!(l.tight_h >= line + l.px(8), "{at}: {} for {line}", l.tight_h);
        assert!(l.row_h > l.tight_h, "{at}");
    }
}

#[test]
fn a_taller_canvas_gives_the_title_more_room_above() {
    let (wide, tall) = (layout(1280, 720), layout(1280, 800));
    assert_eq!(wide.col_w, tall.col_w);
    assert!(tall.title_y > wide.title_y);
    assert!(tall.body_end - tall.body_y > wide.body_end - wide.body_y);
}

#[test]
fn a_window_on_a_list_keeps_the_choice_in_view() {
    for rows in [1, 7, 21, 22, 27] {
        for room in 0..=rows {
            for sel in 0..rows {
                let (first, shown) = window(rows, room, sel);
                assert_eq!(shown, rows.min(room.max(1)));
                assert!(first <= sel && sel < first + shown, "room {room}, row {sel}");
                assert!(first + shown <= rows);
            }
        }
    }
}
