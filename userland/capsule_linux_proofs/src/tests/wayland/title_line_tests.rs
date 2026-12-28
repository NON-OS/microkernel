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

//! That a program named its window, as the log says it: the line the
//! Telegram row of the test image waits on.

use crate::wayland_title_line::line;

const SAID: &[u8] = b"[LINUX] the program named its window\n";

#[test]
fn a_named_window_is_said() {
    assert_eq!(line(b"Telegram"), Some(SAID));
}

#[test]
fn an_empty_name_says_nothing() {
    assert_eq!(line(b""), None);
}

#[test]
fn the_log_never_holds_the_name() {
    for name in [&b"will of Ada.odt"[..], b"Telegram (3) Ada", b"a\nb\x1b[2J"] {
        assert_eq!(line(name), Some(SAID));
    }
}
