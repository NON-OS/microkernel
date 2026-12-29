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

//! Each state drawn into the content area the runner gives the window on a
//! 720p and a 1080p canvas, at the scale the runner learns from each.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use simplex_screen_proofs::model::screen::Screen;
use simplex_screen_proofs::model::state::Model;
use simplex_screen_proofs::ui::manifest::manifest;
use simplex_screen_proofs::ui::paint::paint;
use simplex_screen_proofs::ui::view::View;

use crate::golden::check;
use crate::shot::Shot;
use crate::states;

/// Each canvas and the scale, in quarters, the runner is held to pick for it.
const CANVASES: [(u32, u32, u32); 2] = [(1280, 720, 4), (1920, 1080, 5)];

/// A frame name and the model it is drawn from.
type Drawn = (&'static str, fn() -> Model);

pub const STATES: [Drawn; 9] = [
    ("simplex_01_chat_200", states::chat_200),
    ("simplex_02_group_50", states::group_50),
    ("simplex_03_picture", states::picture),
    ("simplex_04_file_waiting", states::file_waiting),
    ("simplex_05_file_failed", states::file_failed),
    ("simplex_06_no_route", states::no_route),
    ("simplex_07_first_name", states::first_name),
    ("simplex_08_first_empty", states::first_empty),
    ("simplex_09_none_open", states::none_open),
];

/// The window sized as fit_display sizes it, with no dock band.
pub fn shot((dw, dh, quarters): (u32, u32, u32), model: &Model) -> Shot {
    assert_eq!(quarters_for(dw, dh), quarters, "the scale the runner picks for {dw}x{dh}");
    learn_display(dw, dh);
    let mut m = manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters);
    let (w, h) = (c.w, c.h);
    let mut px = vec![0u32; (w * h) as usize];
    let view = View::new(model, Screen::Chats, None);
    paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h }, &view);
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_simplex_window_matches_its_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, state) in STATES {
            check(name, &shot(canvas, &state()));
        }
    }
}
