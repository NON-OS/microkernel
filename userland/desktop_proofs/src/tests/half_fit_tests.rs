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

//! Which windows ask to open on a half of the screen: one whose least size
//! fits a half, on every screen size the desktop runs at; never one whose
//! layout needs more. On a screen too narrow for two the half is the whole
//! width. The bit it asks with is the window manager's own.

use nonos_app_skeleton::clients::wm::TAKES_HALF;
use nonos_app_skeleton::runner::chrome::{quarters_for, work_area};
use nonos_app_skeleton::runner::half_fit::takes_half;
use nonos_app_skeleton::runner::snap_rule::halves::{half, Half};

/// The window manager's kind word, where its bit is written.
const WM_KIND: &str = include_str!("../../../capsule_wm/src/window/kind.rs");

const SCREENS: [(u32, u32); 5] =
    [(1024, 768), (1366, 768), (1920, 1080), (2560, 1440), (3840, 2160)];

#[test]
fn a_window_whose_least_size_fits_a_half_asks_for_one() {
    for (w, h) in SCREENS {
        for band in [0, 72] {
            let (_, _, hw, hh) = half(Half::Left, work_area(w, h, band), quarters_for(w, h));
            assert!(takes_half((hw, hh), w, h, band), "{w}x{h}: exactly a half");
            assert!(takes_half((300, 200), w, h, band), "{w}x{h}: a small least size");
            assert!(!takes_half((hw + 1, hh), w, h, band), "{w}x{h}: a pixel too wide");
            assert!(!takes_half((hw, hh + 1), w, h, band), "{w}x{h}: a pixel too tall");
        }
    }
    assert!(!takes_half((300, 200), 0, 0, 0), "no display, no half");
}

#[test]
fn a_narrow_screen_gives_the_whole_width() {
    let (_, _, hw, _) = half(Half::Left, work_area(1024, 768, 0), quarters_for(1024, 768));
    assert!(hw > 1024 / 2, "the half on a narrow screen is the whole width: {hw}");
    assert!(takes_half((900, 400), 1024, 768, 0));
}

#[test]
fn the_half_bit_is_the_window_manager_s() {
    assert_eq!(TAKES_HALF, 1 << 8);
    assert!(WM_KIND.contains("pub const TAKES_HALF: u32 = 1 << 8;"));
}
