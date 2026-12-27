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

//! The switcher's cards draw their app icons from the masks the toolkit
//! works out once for each size and keeps (toolkit icons/scaled.rs), not
//! worked out pixel by pixel on every press: after the strip is drawn the
//! kept set holds them, and drawing it again keeps no more. Its own binary,
//! so the kept set is this test's alone.

#![cfg(not(feature = "desktop-dock"))]

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::desk::toolkit::icons::kept_bytes;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::state::{track_window_opened, Context};
use desktop_screen_proofs::SCENE_APPS;

fn strip(c: &mut Context) {
    set_scale(c.scale);
    for i in 0..10u32 {
        let app = i as usize % SCENE_APPS.min(c.taskbar.open.len());
        track_window_opened(&mut c.taskbar, 1, 100 + i, app);
        c.switch.focused((100 + i, 1));
    }
    // A run's strip is up until its hold ends, long after the boot's clock.
    c.switch.step(i64::MAX / 4, false);
}

#[test]
fn the_switcher_draws_its_icons_from_the_kept_masks() {
    for (w, h) in [(1024, 768), (3840, 2160)] {
        paint_seen(w, h, strip, |_| ());
        let kept = kept_bytes();
        assert!(kept > 0, "{w}x{h}: the strip's icons were not kept");
        paint_seen(w, h, strip, |_| ());
        assert_eq!(kept_bytes(), kept, "{w}x{h}: drawn again, the icons were worked out again");
    }
}
