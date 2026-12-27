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

//! The window switcher with fifty windows open, after four presses of
//! Alt+Tab, on the 1080p canvas at the usual Text size and at the largest:
//! the strip, the window the run is on ringed, and under the row its name
//! whole and which of the fifty it is. Its own binary, so its scale and
//! Text size race no other frame. SETUP_GOLDEN=update refreshes the frames.

// The frames here are of the desktop with no dock (Cargo.toml).
#![cfg(not(feature = "desktop-dock"))]

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use desktop_screen_proofs::desk::{paint_seen, text_scale};
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::state::{track_window_opened, Context};
use desktop_screen_proofs::SCENE_APPS;

use golden::check;
use shot::Shot;

const OPEN: u32 = 50;

/// Fifty windows, of the dock's apps in turn, each given focus in order,
/// then four presses of Alt+Tab.
fn fifty(c: &mut Context) {
    set_scale(c.scale);
    for i in 0..OPEN {
        let (pid, window_id) = (100 + i, 1);
        let app = i as usize % SCENE_APPS.min(c.taskbar.open.len());
        track_window_opened(&mut c.taskbar, window_id, pid, app);
        c.switch.focused((pid, window_id));
    }
    // A run's strip is up until its hold ends, long after the boot's clock.
    let now = i64::MAX / 4;
    for _ in 0..4 {
        c.switch.step(now, false);
    }
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

#[test]
fn fifty_windows_in_the_switcher_match_their_goldens() {
    let (w, h) = (1920, 1080);
    for (name, steps) in [("desktop_07_switch_fifty", 1), ("desktop_08_switch_fifty_largest", 7)] {
        text_scale::set_steps(steps);
        let (d, ()) = paint_seen(w, h, fifty, |_| ());
        let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
        check(name, &Shot { w, h, px });
    }
    text_scale::set_steps(1);
}
