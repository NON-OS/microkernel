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

//! The app store at every text size up to 200%, on every display scale: the
//! head, the tab strip, the search field, the button of a card, a gate row and
//! the status strip each hold their line, and a card keeps at least the room
//! around its two lines it has at the usual size; at the usual size each is
//! its 1x size. Its own binary, so setting the scale and the text size races
//! no other test.

use nonos_market_proofs::store::ui::metrics::metrics;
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
        let usual = [m.head_h, m.tab_h, m.search_h, m.card_h, m.action_h, m.gate_row_h, m.status_h];
        assert_eq!(usual, [44, 32, 26, 64, 28, 24, 28].map(|n| s.px(n)), "q={q}");
        let room = m.card_h - line(m.name_px) - line(m.body_px);
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (m, what) = (metrics(), format!("q={q} text size {steps}"));
            assert!(line(m.title_px) <= m.head_h, "{what}: the title leaves the head");
            for (name, band) in [("tabs", m.tab_h), ("search", m.search_h), ("button", m.action_h)]
            {
                assert!(line(m.body_px) <= band, "{what}: the {name} band");
            }
            for (name, band) in [("gate row", m.gate_row_h), ("status", m.status_h)] {
                assert!(line(m.small_px) <= band, "{what}: the {name} band");
            }
            let now = m.card_h.saturating_sub(line(m.name_px) + line(m.body_px));
            assert!(now >= room, "{what}: a card has {now} px around its lines, not {room}");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
