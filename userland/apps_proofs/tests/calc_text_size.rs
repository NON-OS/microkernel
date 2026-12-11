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

//! The calculator at every text size up to 200%, on every display scale: a
//! nav entry, a history row, a radix row, a converter heading, unit row and
//! category chip, and a bit number each hold their line; at the usual size
//! each is its 1x size. Its own binary, so setting the scale and the text
//! size races no other test.

use apps_proofs::calc::ui::bits_geom::label_h;
use apps_proofs::calc::ui::convert_geom::{chip, head_h, row};
use apps_proofs::calc::ui::history_geom::row as history_row;
use apps_proofs::calc::ui::metrics::{metrics, px};
use apps_proofs::calc::ui::radix_geom::row_y;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::font::ttf::{line_height, text_scale};

/// The bands, read where the painters read them.
fn bands() -> [i32; 7] {
    let w = 1200;
    let m = metrics();
    [
        m.nav_h,
        history_row(w, 0).h as i32,
        row_y(1) - row_y(0),
        head_h(),
        row(w, true, 0).h as i32,
        chip(w, 0).h as i32,
        label_h(),
    ]
}

#[test]
fn every_text_size_stays_inside_its_band() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        text_scale::set_steps(1);
        let usual = [44, 44, 24, 26, 32, 36, 24].map(px);
        assert_eq!(bands(), usual, "q={q}: the usual text size moved a band");
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (m, what) = (metrics(), format!("q={q} text size {steps}"));
            let (body, mono) = (line_height(m.px_body), line_height(m.px_mono));
            let b = bands();
            for (k, held) in [body, body, mono, body, body, body, body].into_iter().enumerate() {
                assert!(held <= b[k], "{what}: band {k} is {} for a {held} px line", b[k]);
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
