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

//! The band at the foot the cascade keeps clear: the dock's as the shell sets
//! it, and with no band set (the dock off) the work area runs to the foot.

use super::cascade::cascade;
use super::cascade_tests::SCREENS;
use super::constants::{band_for, menubar_for};
use crate::geometry::Rect;

pub(super) fn size(width: u32, height: u32) -> Rect {
    Rect { x: 0, y: 0, width, height }
}

/// The dock's band at scale 1 as the shell sets it with the dock on.
pub(super) const DOCK_BAND: u32 = 80;

pub(super) fn dock_for(w: u32, h: u32) -> u32 {
    band_for(DOCK_BAND, w, h)
}

/* With no band set (the dock off), the work area runs to the foot of the
 * screen: the first window is centred between the bar and the bottom edge, and
 * a window that fits there is never pushed up off it. */
#[test]
fn with_no_band_the_work_area_runs_to_the_foot() {
    for (w, h) in SCREENS {
        let bar = menubar_for(w, h);
        let r = cascade(w, h, 0, 0, size(800, 600));
        assert_eq!(r.y, bar + (h - bar - 600) / 2, "{w}x{h}");
        let tall = size(600, h - bar);
        for open in 0..5 {
            let r = cascade(w, h, 0, open, tall);
            assert_eq!(r.y, bar, "{w}x{h} slot {open}: a window the whole work area tall");
            assert_eq!(r.y + r.height, h, "{w}x{h} slot {open}");
        }
    }
}
