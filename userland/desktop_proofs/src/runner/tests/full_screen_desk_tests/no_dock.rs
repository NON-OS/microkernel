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

//! With no dock the shell opens no window of its own with the window manager
//! and keeps nothing at the foot of the screen, so a full-screen window has
//! the bottom rows at every scale.

use super::super::super::desk::Desk;
use super::no_dock_rig::{bottom_rows_are, desk_full_screen, shell_windows, SHELL};
use super::rig::{APP, SIZES};

#[test]
fn the_shell_opens_no_window_and_keeps_nothing_at_the_foot() {
    for (w, h) in SIZES {
        let mut d = Desk::new(w, h);
        d.open_shell(SHELL);
        assert_eq!(shell_windows(&d), 0, "{w}x{h}: no dock window with the window manager");
        assert!(d.chrome.iter().all(|&c| c == 0), "{w}x{h}: nothing on the chrome");
        // A press at the foot with no window there is the desk's, as
        // anywhere else on it: no hidden dock takes it.
        assert_eq!(d.hit(w / 2, h - 1), SHELL, "{w}x{h}");
        d.assert_consistent("the shell up with no dock");
    }
}

#[test]
fn a_full_screen_window_has_every_bottom_row_at_every_scale() {
    for (w, h) in SIZES {
        let mut d = desk_full_screen(w, h);
        // The band the dock would hold, and more: the window is there.
        assert!(bottom_rows_are(&d, APP, h / 10), "{w}x{h}");
        assert_eq!(shell_windows(&d), 0, "{w}x{h}");
        d.assert_consistent("full screen with no dock");
    }
}
