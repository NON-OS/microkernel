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

//! The dock's band at every scale, as the shell tells the window manager it
//! and the app runtime scales it.

use super::chrome_sizes::SCREENS;
use super::latch::SCALE_LATCH;
use crate::shell_scale::quarters_for;
use crate::ui_font::{px, set_scale};

/* With the dock, the band the shell tells the window manager is its dock and
 * the gap under it, and the runtime scales it as the shell draws them. */
#[test]
fn the_dock_band_is_the_shells_dock_at_every_scale() {
    let _held = SCALE_LATCH.lock().unwrap_or_else(|e| e.into_inner());
    use crate::render::layout::{bottom_dock_rect, dock_area_rect, foot_top, FOOT_BAND_LOGICAL};
    use crate::runner::chrome::{band_for, work_area};
    for (w, h) in SCREENS {
        set_scale(quarters_for(w, h));
        assert_eq!(band_for(FOOT_BAND_LOGICAL, w, h), px(64) + px(16), "{w}x{h}");
        // A new window is placed in the work area: from the foot of the bar
        // to the top of the dock's band, the full width.
        let (x, y, ww, wh) = work_area(w, h, FOOT_BAND_LOGICAL);
        assert_eq!((x, y, ww), (0, px(46), w), "{w}x{h}");
        assert_eq!(y + wh, h - px(64) - px(16), "{w}x{h}");
        assert_eq!(foot_top(w, h), bottom_dock_rect(w, h).y, "{w}x{h}");
        // A dock repaint commits its panel, its shadow round it and the rows
        // under it, so a dock hidden over a full-screen window leaves none.
        let (d, a) = (bottom_dock_rect(w, h), dock_area_rect(w, h));
        assert!(a.x + px(3) <= d.x && a.y + px(3) <= d.y, "{w}x{h}");
        assert!(a.x + a.width >= d.x + d.width + px(3), "{w}x{h}");
        assert_eq!(a.y + a.height, h, "{w}x{h}");
    }
    set_scale(4);
}
