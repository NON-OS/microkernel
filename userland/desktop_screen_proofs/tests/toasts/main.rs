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

//! The toasts' panel full, three notices up at once, one of each level, the
//! last as long as a toast can say, on the 1080p canvas at the usual Text
//! size and at the largest: each reads whole in its box, oldest at the top.
//! Its own binary, so its scale and Text size race no other frame.
//! SETUP_GOLDEN=update refreshes the frames.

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
use desktop_screen_proofs::state::toast::{UptimeMs, TOAST_TEXT_MAX};
use desktop_screen_proofs::state::{Context, NotifyLevel};

use golden::check;
use shot::Shot;

/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;

const SAID: [(&[u8], NotifyLevel); 3] = [
    (b"Terminal opened", NotifyLevel::Info),
    (b"Files: the disk is almost full, 300 MB left", NotifyLevel::Warn),
    (b"Files: the copy stopped, the disk is out of room", NotifyLevel::Error),
];

/// Three notices put up a second apart, the last just now.
fn three(c: &mut Context) {
    set_scale(c.scale);
    for (i, (text, level)) in SAID.iter().enumerate() {
        c.toasts.push(text, *level, UptimeMs(NOW - 2000 + 1000 * i as i64));
    }
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

#[test]
fn a_full_panel_of_toasts_matches_its_goldens() {
    assert_eq!(SAID[2].0.len(), TOAST_TEXT_MAX, "the last says as much as a toast holds");
    let (w, h) = (1920, 1080);
    for (name, steps) in [("desktop_09_toasts_three", 1), ("desktop_10_toasts_three_largest", 7)] {
        text_scale::set_steps(steps);
        let (d, up) = paint_seen(w, h, three, |c| c.toasts.iter_live().count());
        assert_eq!(up, SAID.len(), "all three are up at {name}");
        let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
        check(name, &Shot { w, h, px });
    }
    text_scale::set_steps(1);
}
