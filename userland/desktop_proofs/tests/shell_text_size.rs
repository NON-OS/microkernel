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

//! The bands of the shell at every text size up to 200%, on every display scale:
//! the menu bar, the input menu head and rows and the cells of the switcher are
//! their logical height at the usual size, and at every size each holds its
//! lines. Its own binary, so setting the scale and the text size races no
//! other test.

use desktop_proofs::switch_geometry::{cell, panel, CELL_H, TILE};
use desktop_proofs::ui_font::{
    input_head_h, input_row_h, line_h, menubar_h, px, set_scale, MENU_PX, TITLE_PX, UI_PX,
};
use nonos_toolkit::font::ttf::text_scale;

/// Each band, the height of the text it holds, and its logical height.
fn bands() -> [(u32, u32, u32); 4] {
    let switch_cell = cell(panel(1920, 1080, 3), 0).h;
    [
        (menubar_h(), line_h(MENU_PX), 46),
        (input_head_h(), px(20) + line_h(TITLE_PX) + line_h(UI_PX) * 4 / 3, 92),
        (input_row_h(), line_h(UI_PX) + px(4), 32),
        (switch_cell, px(10 + TILE + 10) + line_h(UI_PX), CELL_H),
    ]
}

#[test]
fn every_shell_band_holds_its_lines_at_every_text_size() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        text_scale::set_steps(1);
        for (h, _, logical) in bands() {
            assert_eq!(h, px(logical), "q={q}: the usual text size moved a band");
        }
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            for (k, (h, text, _)) in bands().into_iter().enumerate() {
                assert!(text < h, "q={q} text size {steps}: band {k} is {h} for {text}");
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
