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
//! other binary test, and its tests take turns (`SCALE`).

use desktop_proofs::switch_geometry::{cell, cell_w, panel, CELL_H, TILE};
use desktop_proofs::ui_font::{
    input_head_h, input_row_h, line_h, menubar_h, px, set_scale, MENU_PX, TITLE_PX, UI_PX,
};
use nonos_toolkit::font::ttf::text_scale;

/// Held by each test: they set the one display scale and text size.
static SCALE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Each band, the height of the text it holds, and its logical height.
fn bands() -> [(u32, u32, u32); 4] {
    let switch_cell = cell(panel(1920, 1080, 3, 1, cell_w(0)), 0, cell_w(0)).h;
    [
        (menubar_h(), line_h(MENU_PX), 46),
        (input_head_h(), px(20) + line_h(TITLE_PX) + line_h(UI_PX) * 4 / 3, 92),
        (input_row_h(), line_h(UI_PX) + px(4), 32),
        (switch_cell, px(10 + TILE + 10) + line_h(UI_PX), CELL_H),
    ]
}

#[test]
fn every_shell_band_holds_its_lines_at_every_text_size() {
    let _held = SCALE.lock().unwrap_or_else(|e| e.into_inner());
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

/// The Launchpad (the `desktop-dock` lane): its title line, search field and
/// grid where they are at the usual size, each below what is above it with
/// room at every size, and a cell that holds its tile and name.
#[cfg(feature = "desktop-dock")]
#[test]
fn the_launchpad_keeps_its_lines_apart_at_every_text_size() {
    use desktop_proofs::ui_font::{
        launchpad_cell_h, launchpad_grid_top, launchpad_search_h, launchpad_search_y,
        launchpad_tile, launchpad_title_y,
    };
    use nonos_toolkit::widgets::Label;
    let _held = SCALE.lock().unwrap_or_else(|e| e.into_inner());
    for q in [4, 5, 6, 8] {
        set_scale(q);
        text_scale::set_steps(1);
        let usual =
            [launchpad_search_y(), launchpad_search_h(), launchpad_grid_top(), launchpad_cell_h()];
        assert_eq!(
            usual,
            [96, 36, 168, 108].map(px),
            "q={q}: the usual text size moved the Launchpad"
        );
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (tile, gap) = launchpad_tile();
            let below_title = launchpad_title_y() + line_h(TITLE_PX);
            assert!(
                below_title < launchpad_search_y(),
                "q={q} size {steps}: the title meets the search"
            );
            assert!(line_h(UI_PX) < launchpad_search_h(), "q={q} size {steps}: the search field");
            assert!(
                launchpad_search_y() + launchpad_search_h() < launchpad_grid_top(),
                "q={q} size {steps}"
            );
            let name = Label::new("").size().1;
            assert!(tile + gap + name <= launchpad_cell_h(), "q={q} size {steps}: a cell's name");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
