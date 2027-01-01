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

//! What tests/terminal_tabs_cost and tests/terminal_tabs_flood read and
//! set in a Terminal's tabs: output fed as a program's, what a history
//! holds, and how far each tab's output has come; and, for
//! terminal_screen_proofs, a Terminal that opens on the shell.

use crate::term::Terminal;

/// Bytes into the tab in front as a program's output would come.
pub fn feed_as_program(t: &mut Terminal, bytes: &[u8]) {
    t.cur().scrollback.feed_raw(bytes);
}

/// What the tab in front's history and its link targets hold, in bytes.
pub fn history_held(t: &Terminal) -> usize {
    let vt = &t.cur_ref().scrollback.vt;
    vt.history_bytes() + vt.link_bytes()
}

/// Each tab, in order: how many writes it has been fed, what its history and
/// link targets hold, and whether a program holds its prompt.
pub fn each_tab(t: &Terminal) -> Vec<(u64, usize, bool)> {
    t.tabs
        .iter()
        .map(|s| {
            let vt = &s.scrollback.vt;
            (s.scrollback.fed, vt.history_bytes() + vt.link_bytes(), s.fg_running)
        })
        .collect()
}

/// A Terminal that opens on the shell, as one whose prefs say it was left
/// there does: the street not shown.
pub fn open_on_shell(t: &mut Terminal) {
    t.world.on = false;
}

/// What the search bar of the tab in front holds, if it is open.
pub fn searched(t: &Terminal) -> Option<&str> {
    t.cur_ref().find.as_ref().map(|f| f.query.as_str())
}
