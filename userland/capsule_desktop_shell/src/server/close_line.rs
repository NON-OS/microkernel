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

//! The line the serial gets when a window of an app closes, by any path: its
//! own close button, the end of its process (the terminal `kill`, the process
//! manager's End), or a crash. The window manager tells the shell of each
//! (NOTIFY_KIND_CLOSED), and the shell holds Debug, so it says the line.
//!
//! `[WIN-CLOSE] <label> closed: pid <p> window <w>`, the label the launcher
//! knows the app by, or `a window` for one it did not see open. `log
//! WIN-CLOSE` in the Terminal reads them back on a laptop with no serial port.

use nonos_app_skeleton::log_line::Line;

/// The area `log WIN-CLOSE` finds the lines by.
pub const AREA: &[u8] = b"WIN-CLOSE";

/// The line for window `window_id` of `pid` closed, named `label` when the
/// shell knows its app.
pub fn closed(label: Option<&[u8]>, pid: u32, window_id: u32) -> Line {
    let line = Line::new(AREA).text(label.unwrap_or(b"a window")).text(b" closed: pid ");
    line.num(i64::from(pid)).text(b" window ").num(i64::from(window_id))
}
