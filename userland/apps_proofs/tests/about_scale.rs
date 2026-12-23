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

//! About keeps logical sizes and draws them at the display scale: at 1x,
//! 1.25x, 1.5x and 2x every size of the frame is its 1x size through the
//! scale, and a notch is three arrow steps. Its own binary, so setting the
//! scale races no other test.

use apps_proofs::about::scroll_wheel::{wheel_step, wheel_to};
use apps_proofs::about::section::SECTIONS;
use apps_proofs::about::ui::metrics::{frame, scroll_step, WIN_H, WIN_W};
use apps_proofs::about::ui::nav_geom::rect;
use apps_proofs::about::ui::proofs::sizes::{pane, Sizes};
use nonos_toolkit::design::scale::{scale, set_scale};

/// Every length, then every font size, the frame lays out with.
#[rustfmt::skip]
fn sizes() -> (Vec<u32>, Vec<f32>) {
    let s = scale();
    let f = frame(s.px(WIN_W), s.px(WIN_H));
    let lengths = [
        f.rail_w, f.nav_top, f.nav_h, f.nav_x, f.foot_h, f.foot_pad, f.foot_gap, f.key_gap,
        f.name_up, f.name_step, scroll_step(),
    ];
    (lengths.to_vec(), vec![f.nav_px, f.foot_px])
}

#[test]
fn every_size_grows_with_the_scale_and_the_window_still_holds_it() {
    set_scale(4);
    let (lengths, fonts) = sizes();
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        let px = lengths.iter().map(|&n| s.px(n)).collect();
        let want = (px, fonts.iter().map(|&f| s.font(f)).collect());
        assert_eq!(sizes(), want, "q={q}: a size is not its 1x size at the scale");
        let step = wheel_step();
        assert_eq!(step, 3 * scroll_step(), "q={q}: a notch is not three arrow steps");
        assert_eq!((wheel_to(0, 9999, -1), wheel_to(2 * step, 9999, 1)), (step, step), "q={q}");
        assert_eq!((wheel_to(10, 9999, 1), wheel_to(9990, 9999, -1)), (0, 9999), "q={q}");
        let (w, h) = (s.px(WIN_W), s.px(WIN_H));
        let (pane, f) = (pane(w, h, &Sizes::of(w, h)), frame(w, h));
        assert!(pane.x >= f.rail_w && pane.x + pane.w <= w, "q={q}: pane x");
        assert!(pane.y + pane.h + f.foot_h <= h, "q={q}: the pane meets the foot");
        let last = rect(&f, SECTIONS.len() - 1);
        assert!(last.y + last.h + f.name_up + f.foot_h <= h, "q={q}: the rail meets the name");
    }
    set_scale(4);
}
