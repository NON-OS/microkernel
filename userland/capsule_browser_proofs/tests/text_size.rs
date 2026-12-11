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

//! The chrome of the browser at every text size up to 200%, on every display
//! scale: a sidebar row holds its label, and an internal page list row
//! keeps at least the room around its title and note it has at the usual
//! size; at the usual size each is its 1x size. Its own binary, so setting
//! the scale and the text size races no other test.

use capsule_browser_proofs::browser::ui::list_geom::ListGeom;
use capsule_browser_proofs::browser::ui::sidebar_geom::row_h;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::{line_height, text_scale};

fn body_line() -> i32 {
    line_height(scale().font(TextRole::Body.px())).max(0)
}

#[test]
fn every_text_size_stays_inside_its_row() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        text_scale::set_steps(1);
        let list = ListGeom::new(1400, 900, 0).row_h;
        let usual = (row_h(), list);
        assert_eq!(usual, (s.px(38) as i32, s.px(56) as i32), "q={q}: the usual size moved");
        let room = list - 2 * body_line();
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let what = format!("q={q} text size {steps}");
            assert!(body_line() <= row_h(), "{what}: a sidebar label leaves its row");
            let now = ListGeom::new(1400, 900, 0).row_h - 2 * body_line();
            assert!(now >= room, "{what}: a list row has {now} px around its lines, not {room}");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
