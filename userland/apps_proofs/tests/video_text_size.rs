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

//! The video player at every text size up to 200%, on every display scale:
//! the line box text is centred in is never shorter than the body line the
//! toolkit draws, and a folder in the rail and an entry in the sidebar each
//! hold their label; at the usual size each is its 1x size. Its own binary,
//! so setting the scale and the text size races no other test.

use apps_proofs::ui::frame::geom::nav_item;
use apps_proofs::ui::text::{body_px, line_h};
use apps_proofs::ui::view::rail_geom::rail_row;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::{line_height, text_scale};
use nonos_toolkit::widgets::Rect;

#[test]
fn every_text_size_stays_inside_its_row() {
    let body = Rect { x: 0, y: 0, w: 1600, h: 1000 };
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        text_scale::set_steps(1);
        let usual = (line_h(), rail_row(body, 0).h, nav_item(1600, 0).h);
        assert_eq!(usual, (s.px(21), s.px(36), s.px(40)), "q={q}: the usual size moved");
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (drawn, what) =
                (line_height(body_px()).max(0) as u32, format!("q={q} size {steps}"));
            assert!(drawn <= line_h(), "{what}: the line box is shorter than the line");
            assert!(drawn <= rail_row(body, 0).h, "{what}: a folder leaves its row");
            assert!(drawn <= nav_item(1600, 0).h, "{what}: a sidebar entry");
            let (a, b) = (rail_row(body, 0), rail_row(body, 1));
            assert_eq!(b.y - a.y, a.h, "{what}: the rail's rows step by their height");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
