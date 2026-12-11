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

//! About at every text size up to 200%, on every display scale: a nav entry,
//! the head, the status strip, a key and value row, the line of a pair, a chain
//! row and a line step each hold their line, the sidebar stays inside the
//! window, and a pair and the hero keep the room around their lines they
//! have at the usual size; at the usual size each is its 1x size. Its own
//! binary, so setting the scale and the text size races no other test.

use apps_proofs::about::section::SECTIONS;
use apps_proofs::about::ui::metrics::{metrics, WIN_H};
use apps_proofs::about::ui::nav_geom::rect;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::{line_height, text_scale};

fn line(px: f32) -> u32 {
    line_height(px).max(0) as u32
}

#[test]
fn every_text_size_stays_inside_its_band() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        text_scale::set_steps(1);
        let m = metrics();
        let usual =
            [m.nav_h, m.head_h, m.status_h, m.kv_row_h, m.pair_line, m.chain_h, m.line_step];
        assert_eq!(usual, [36, 46, 26, 26, 24, 30, 24].map(|n| s.px(n)), "q={q}");
        assert_eq!((m.pair_h, m.hero_h), (s.px(50), s.px(124)), "q={q}: the blocks");
        let pair_room = m.pair_h - 2 * line(m.body_px);
        let hero_room = m.hero_h - line(m.value_px) - line(m.body_px);
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (m, what) = (metrics(), format!("q={q} text size {steps}"));
            assert!(line(m.title_px) <= m.head_h, "{what}: the title leaves the head");
            let body = line(m.body_px);
            let bands = [m.nav_h, m.status_h, m.kv_row_h, m.pair_line, m.chain_h, m.line_step];
            for (k, b) in bands.into_iter().enumerate() {
                assert!(body <= b, "{what}: band {k} is {b} for a {body} px line");
            }
            assert!(m.pair_h - 2 * body >= pair_room, "{what}: a pair's room");
            assert!(m.hero_h - line(m.value_px) - body >= hero_room, "{what}: the hero's room");
            let last = rect(SECTIONS.len() - 1);
            assert!(last.y + last.h <= s.px(WIN_H), "{what}: the sidebar leaves the window");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
