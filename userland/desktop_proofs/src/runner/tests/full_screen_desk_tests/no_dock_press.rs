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

//! With no dock a press at the foot is the window's, through minimise,
//! restore and close, and the pointer at the bottom edge brings up nothing.

use super::no_dock_rig::{bottom_rows_are, desk_full_screen, shell_windows, SHELL};
use super::rig::APP;

#[test]
fn the_pointer_at_the_bottom_edge_brings_up_nothing() {
    let mut d = desk_full_screen(1280, 800);
    d.motion(640, 799);
    assert_eq!(shell_windows(&d), 0, "no dock comes up");
    assert!(bottom_rows_are(&d, APP, 80));
    d.press(640, 790);
    d.release(640, 790);
    assert_eq!(d.shell_presses, 0, "the window took the press at its foot");
    d.assert_consistent("pointer at the bottom edge with no dock");
}

#[test]
fn minimise_restore_and_close_leave_the_foot_to_the_windows() {
    let mut d = desk_full_screen(1920, 1080);
    d.minimize(APP);
    assert_eq!(shell_windows(&d), 0, "no dock comes back when the window goes");
    assert_eq!(d.hit(960, 1079), SHELL, "the desk under it");
    d.restore_window(APP);
    assert!(bottom_rows_are(&d, APP, 108), "restored full screen, the foot is the window's");
    assert_eq!(shell_windows(&d), 0);
    d.close(APP);
    assert_eq!(shell_windows(&d), 0);
    assert_eq!(d.hit(960, 1079), SHELL);
    d.assert_consistent("closed with no dock");
}
