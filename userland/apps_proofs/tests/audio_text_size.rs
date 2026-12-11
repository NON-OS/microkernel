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

//! The audio player at every text size up to 200%, on every display scale:
//! a track row holds its title and artist, an "Up next" row its title above
//! the middle and its artist below, a nav entry its label, and a download
//! card its name, status and bar; the boxes the player measures text by grow
//! with the text; at the usual size every row is its 1x size. Its own binary,
//! so setting the scale and the text size races no other test.

use apps_proofs::audio_ui::geometry::Rect;
use apps_proofs::audio_ui::metrics::{cap_h, line_h, metrics, px};
use apps_proofs::audio_ui::screen::downloads_geom::row_rect;
use apps_proofs::audio_ui::screen::lib_geom::row_h;
use apps_proofs::audio_ui::shell::chrome_geom::nav_row;
use apps_proofs::audio_ui::shell::rail_geom::qrow_h;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::font::ttf::{line_height, text_scale};

/// The rows' heights, read where the painters read them.
fn rows() -> (i32, i32, i32, i32) {
    let r = Rect::new(0, 0, 1600, 4000);
    (row_h(), qrow_h(), nav_row(r, 0).h, row_rect(r, 0).h)
}

/// What each row draws in it, by the boxes the player measures text with.
fn texts() -> (i32, i32, i32, i32) {
    let m = metrics();
    let two = line_h(m.item) + line_h(m.secondary);
    let half = (cap_h(m.secondary) + m.s1).max(m.s1 + line_h(m.label));
    (two, half * 2, line_h(m.item), two)
}

/// Each row less the text drawn in it: the room around the text.
fn room() -> [i32; 4] {
    let (r, t) = (rows(), texts());
    [r.0 - t.0, r.1 - t.1, r.2 - t.2, r.3 - t.3]
}

#[test]
fn every_row_keeps_its_room_at_every_text_size() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        text_scale::set_steps(1);
        let usual = (px(54), px(46), px(42), px(84));
        assert_eq!(rows(), usual, "q={q}: the usual text size moved a row");
        let at_usual = room();
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (m, what) = (metrics(), format!("q={q} text size {steps}"));
            let drawn = line_height(m.item).max(0);
            assert!(drawn <= line_h(m.item), "{what}: a measured line is shorter than drawn");
            for (k, (now, was)) in room().into_iter().zip(at_usual).enumerate() {
                assert!(now >= was, "{what}: row {k} has {now} px around its text, not {was}");
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
