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

//! Where the window manager opens the Terminal first on the 1920x1080 screen.

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::runner::chrome::menubar_for;
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::App;

use super::frame::{foot_band, foot_top};

/// Where the window manager opens the Terminal first on the 1920x1080 screen
/// (its cascade centres a first window in the work area, whatever origin the
/// manifest asked for): centred across, and between the bar and the band at
/// the foot (the dock's, or the bottom edge with no dock).
#[test]
fn it_opens_centred_and_roomy_on_a_1080p_screen() {
    let _alone = super::frame::alone();
    let (w, h) = (1920, 1080);
    let at = fit_manifest(Terminal::new().manifest(), w, h, foot_band());
    let asked = crate::geometry::Rect {
        x: at.initial_x,
        y: at.initial_y,
        width: at.width,
        height: at.height,
    };
    let band = crate::constants::band_for(foot_band(), w, h);
    let r = crate::cascade::cascade(w, h, band, 0, asked);
    let box_ = (r.x, r.y, r.width, r.height);
    let right = w - (r.x + r.width);
    let top = r.y - menubar_for(w, h);
    let bottom = foot_top(w, h) - (r.y + r.height);
    assert!(r.x.abs_diff(right) <= 2, "{box_:?}: not centred across");
    assert!(top.abs_diff(bottom) <= 2, "{box_:?}: not centred between bar and dock");
    assert!(r.width * 100 >= w * 60, "{}: under 60% of the width", r.width);
    assert!(r.height >= 720, "{}: too short for 30 rows", r.height);
}
