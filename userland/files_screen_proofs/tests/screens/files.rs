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
//! 1080p, 1440p and 2160p canvas, at the scale the runner learns from it.

use files_screen_proofs::fm::layout_measure::measure;
use files_screen_proofs::fm::manifest::manifest;
use files_screen_proofs::fm::paint::paint;
use files_screen_proofs::fm::state::State;
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;

use crate::golden::check;
use crate::shot::Shot;
use crate::states;

/// Each canvas and the scale, in quarters, the runner is held to pick for it.
const CANVASES: [(u32, u32, u32); 3] = [(1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

/// A frame name and the state it is drawn in.
type Drawn = (&'static str, fn() -> State);

const STATES: [Drawn; 8] = [
    ("files_01_home", states::home),
    ("files_02_list", states::documents_list),
    ("files_03_grid", states::root_grid),
    ("files_04_store_silent", states::store_silent),
    ("files_05_new_folder", states::new_folder),
    ("files_06_help", states::help),
    ("files_16_kept", states::kept_and_shut),
    ("files_17_keep_asked", states::keep_asked),
];

/// The window sized as fit_display sizes it, with no dock band, and the
/// paint of the window without its sync of folder sizes and place
/// counts, which ask the store: the states carry what a sync would have.
fn shot((dw, dh, quarters): (u32, u32, u32), state: fn() -> State) -> Shot {
    assert_eq!(quarters_for(dw, dh), quarters, "the scale the runner picks for {dw}x{dh}");
    learn_display(dw, dh);
    // The manifest size is logical: the runner scales it before fitting it.
    let mut m = manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters);
    let (w, h) = (c.w, c.h);
    let mut s = state();
    (s.win_w, s.win_h) = (w, h);
    measure(&mut s, h);
    let mut px = vec![0u32; (w * h) as usize];
    paint(&s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_files_window_matches_its_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, state) in STATES {
            check(name, &shot(canvas, state));
        }
    }
}
