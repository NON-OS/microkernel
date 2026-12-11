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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! Processes at every text size up to 200%, on every display scale: each band
//! holds the text drawn in it, the search field and the chips stay inside
//! the head, a table row holds the line of a cell, and the last entry of the sidebar is
//! still inside the window. Its own binary, so setting the scale and the text
//! size races no other test.

use apps_proofs::metrics::{metrics, WIN_H};
use apps_proofs::pm::state::SCREENS;
use apps_proofs::pm::ui::nav_geom::row_y;
use apps_proofs::pm::ui::table_geom::row_h;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::{line_height, text_scale};

fn line(px: f32) -> u32 {
    line_height(px).max(0) as u32
}

#[test]
fn every_text_size_stays_inside_its_band_and_the_window() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let h = scale().px(WIN_H);
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (m, what) = (metrics(), format!("q={q} text size {steps}"));
            let body = line(m.body_px);
            assert!(body <= m.nav_h, "{what}: a screen name leaves its entry");
            assert!(line(m.title_px) <= m.head_h, "{what}: the title leaves the head");
            assert!(m.search_h <= m.head_h && body <= m.search_h, "{what}: the search field");
            assert!(m.chip_h <= m.head_h && body <= m.chip_h, "{what}: a filter chip");
            assert!(body <= m.status_h, "{what}: the status line leaves its strip");
            assert!(body <= m.insp_field_h, "{what}: an inspector field leaves its line");
            assert!(body <= m.insp_btn_h, "{what}: End Process leaves its button");
            assert!(body <= row_h(), "{what}: a cell leaves its table row");
            let second = m.side_foot_top + m.side_foot_line + body;
            assert!(body <= m.side_foot_line && second <= m.side_foot_h, "{what}: the foot");
            let last = row_y(SCREENS.len() - 1) + m.nav_h;
            assert!(last + m.side_foot_h <= h, "{what}: the sidebar leaves the window");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
