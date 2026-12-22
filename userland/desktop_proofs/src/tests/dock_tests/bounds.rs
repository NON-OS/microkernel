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

//! The edges of the shell's window book (state/taskbar/windows.rs, expect.rs):
//! an app index past the dock's apps tracks no window and waits for none, and
//! past TRACKED_MAX windows the oldest is let go so the book stays its size.

use super::rig::STORE_PID;
use crate::taskbar::{expect_window, new_taskbar_state, track_window_opened, Uptime};

#[test]
fn an_app_past_the_docks_apps_is_neither_tracked_nor_waited_for() {
    let mut t = new_taskbar_state();
    let past = t.open.len();
    track_window_opened(&mut t, 1, STORE_PID, past);
    assert!(t.windows.is_empty(), "no window tracked for app {past}");
    expect_window(&mut t, past, Uptime(1000));
    assert!(t.expecting.is_empty(), "no wait for app {past}");
}

#[test]
fn past_sixty_four_windows_the_oldest_is_let_go() {
    let mut t = new_taskbar_state();
    for id in 1..=65u32 {
        track_window_opened(&mut t, id, STORE_PID, 0);
    }
    assert_eq!(t.windows.len(), 64);
    assert_eq!(t.windows[0].window_id, 2, "window 1, the oldest, went");
    assert_eq!(t.windows[63].window_id, 65);
}
