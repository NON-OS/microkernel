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

//! Files on the right half of the screen, as it opens beside the Terminal:
//! the content area a half gives the window on a 1366x768, a 1080p and a
//! 2160p screen, with no dock band, at every screen the whole window's
//! goldens draw. Its least size fits each half, so it asks for one. On each
//! the info panel gives its strip to the listing, and the control strip,
//! every control in it, stands clear of the back and forward buttons.

use files_screen_proofs::fm::header_layout::tool_slots;
use files_screen_proofs::fm::header_nav::nav_right;
use files_screen_proofs::fm::layout::info_shown;
use files_screen_proofs::fm::layout_measure::measure;
use files_screen_proofs::fm::manifest::LEAST;
use files_screen_proofs::fm::paint::paint;
use files_screen_proofs::fm::state::State;
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for, work_area};
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::runner::snap_rule::{half, Side};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;

use crate::golden::check;
use crate::shot::Shot;
use crate::states;

/// A frame name and the state it is drawn in.
type Drawn = (&'static str, fn() -> State);

const STATES: [Drawn; 8] = [
    ("files_half_01_home", states::home),
    ("files_half_02_list", states::documents_list),
    ("files_half_03_grid", states::root_grid),
    ("files_half_04_store_silent", states::store_silent),
    ("files_half_05_new_folder", states::new_folder),
    ("files_half_06_help", states::help),
    ("files_half_07_kept_and_shut", states::kept_and_shut),
    ("files_half_08_keep_asked", states::keep_asked),
];

/// The screens a half is drawn on.
pub const SCREENS: [(u32, u32); 3] = [(1366, 768), (1920, 1080), (3840, 2160)];

/// The content area of a window on the right half of a `dw` by `dh` screen.
pub fn half_content(dw: u32, dh: u32) -> (u32, u32) {
    learn_display(dw, dh);
    let q = quarters_for(dw, dh);
    let (_, _, w, h) = half(Side::Right, work_area(dw, dh, 0), q);
    let c = content_rect_at(w, h, false, q);
    (c.w, c.h)
}

fn shot((dw, dh): (u32, u32), state: fn() -> State) -> Shot {
    let (w, h) = half_content(dw, dh);
    let mut s = state();
    (s.win_w, s.win_h) = (w, h);
    measure(&mut s, h);
    let mut px = vec![0u32; (w * h) as usize];
    paint(&s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

#[test]
fn files_on_a_half_matches_its_goldens() {
    for screen in SCREENS {
        let (dw, dh) = screen;
        let (w, h) = half_content(dw, dh);
        assert!(takes_half(named_least(LEAST, dw, dh), dw, dh, 0), "{dw}x{dh}: no half");
        assert!(!info_shown(w), "{dw}x{dh}: the info panel in a half {w} wide");
        let mut s = states::documents_list();
        (s.win_w, s.win_h) = (w, h);
        let slots = tool_slots(&s);
        assert_eq!(slots.len(), 6, "{dw}x{dh}: a control left out");
        assert!(slots[0].x > nav_right(), "{dw}x{dh}: the strip over the back button");
        for (name, state) in STATES {
            check(name, &shot(screen, state));
        }
    }
}
