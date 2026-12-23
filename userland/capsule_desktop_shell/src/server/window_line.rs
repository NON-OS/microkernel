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

//! The lines the serial gets as an app's window opens and goes in and out
//! of full screen, beside the close line (close_line.rs). The window
//! manager tells the shell of each (NOTIFY_KIND_OPENED, _FULL_SCREEN: on
//! when the window covers the dock's band, off when it no longer does),
//! and the shell holds Debug, so it says them.
//!
//! `[WIN-OPEN] <label> opened: pid <p> window <w> at <x>,<y>`, where the
//! window manager put it, and
//! `[WIN-FULL] <label> full screen on|off: pid <p> window <w>`, the label
//! the launcher knows the app by, or `a window`. `log WIN-OPEN` and `log
//! WIN-FULL` in the Terminal read them back.

use nonos_app_skeleton::log_line::Line;

/// The areas `log` finds the lines by.
pub const OPEN: &[u8] = b"WIN-OPEN";
pub const FULL: &[u8] = b"WIN-FULL";

/// The line for window `window_id` of `pid` opened at `(x, y)`.
pub fn opened(label: Option<&[u8]>, pid: u32, window_id: u32, (x, y): (u32, u32)) -> Line {
    let line = Line::new(OPEN).text(label.unwrap_or(b"a window")).text(b" opened: pid ");
    let line = line.num(i64::from(pid)).text(b" window ").num(i64::from(window_id));
    line.text(b" at ").num(i64::from(x)).text(b",").num(i64::from(y))
}

/// The line for window `window_id` of `pid` gone full screen (`on`) or out
/// of it.
pub fn full_screen(label: Option<&[u8]>, pid: u32, window_id: u32, on: bool) -> Line {
    let state: &[u8] = if on { b" full screen on: pid " } else { b" full screen off: pid " };
    let line = Line::new(FULL).text(label.unwrap_or(b"a window")).text(state);
    line.num(i64::from(pid)).text(b" window ").num(i64::from(window_id))
}
