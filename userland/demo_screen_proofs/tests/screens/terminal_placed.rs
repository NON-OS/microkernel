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

//! Where the window manager opens the Terminal first: on the right half of
//! the screen, on every screen from 1366 by 768 up, its least size inside
//! the half; on a screen too narrow for two, the whole width.

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::runner::chrome::{learn_display, menubar_for, quarters_for};
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::App;

use super::frame::foot_band;

const SCREENS: [(u32, u32); 5] =
    [(1024, 768), (1366, 768), (1920, 1080), (2560, 1440), (3840, 2160)];

/// The Terminal names a least size; on each screen it fits a half, so the
/// Terminal asks for one, and the first window takes the right half, with
/// room for thirty rows on a 1080p screen.
#[test]
fn it_opens_on_the_right_half_of_every_screen() {
    let _alone = super::frame::alone();
    let named = Terminal::new().min_size().expect("the Terminal names its least size");
    for (w, h) in SCREENS {
        learn_display(w, h);
        let least = named_least(named, w, h);
        assert!(takes_half(least, w, h, foot_band()), "{w}x{h}: {least:?} fits no half");
        let (bar, band) = (menubar_for(w, h), crate::constants::band_for(foot_band(), w, h));
        let work = (0, bar, w, h - bar - band);
        let q = quarters_for(w, h);
        let r = crate::open_rule::free_half(&[work], q, &[]).expect("an empty screen has a half");
        assert_eq!(r, crate::halves::half(crate::halves::Half::Right, work, q), "{w}x{h}");
        assert!(r.2 >= least.0 && r.3 >= least.1, "{w}x{h}: {r:?} under {least:?}");
        if (w, h) == (1920, 1080) {
            assert!(r.3 >= 720, "{}: too short for 30 rows", r.3);
        }
    }
}
