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

//! With no dock: the shell's windows with the window manager, the screen's
//! bottom rows, and a desk with a window made full screen.

use super::super::super::desk::Desk;
use super::rig::APP;

pub(super) const SHELL: u32 = 5;

/// The shell's windows with the window manager: none, with no dock.
pub(super) fn shell_windows(d: &Desk) -> usize {
    d.windows.windows().filter(|w| w.owner_pid == SHELL).count()
}

/// Every pixel of the bottom `rows` rows shows `pid`, and a press on each
/// goes to it.
pub(super) fn bottom_rows_are(d: &Desk, pid: u32, rows: u32) -> bool {
    let (w, h) = (d.width, d.height);
    (h - rows..h).all(|y| (0..w).all(|x| d.shown_at(x, y) == pid && d.hit(x, y) == pid))
}

pub(super) fn desk_full_screen(w: u32, h: u32) -> Desk {
    let mut d = Desk::new(w, h);
    d.open_shell(SHELL);
    d.open(APP, (200, 150, 640, 480), 0);
    d.green(APP);
    d
}
