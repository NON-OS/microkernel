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

//! The `[WIN-CLOSE]` line a closed window leaves on the serial: the shape a
//! soak waits for, one line, whatever the label holds.

use crate::shell_close_line::closed;

#[test]
fn a_named_window_says_its_label_pid_and_window() {
    let line = closed(Some(b"Files"), 41, 3);
    assert_eq!(line.bytes(), b"[WIN-CLOSE] Files closed: pid 41 window 3\n");
}

#[test]
fn a_window_the_shell_did_not_see_open_is_a_window() {
    let line = closed(None, 7, 12);
    assert_eq!(line.bytes(), b"[WIN-CLOSE] a window closed: pid 7 window 12\n");
}

#[test]
fn a_label_never_breaks_the_line() {
    let line = closed(Some(b"two\nlines\r"), 1, 2);
    assert_eq!(line.bytes(), b"[WIN-CLOSE] two lines  closed: pid 1 window 2\n");
    let long = [b'x'; 400];
    let line = closed(Some(&long), u32::MAX, u32::MAX);
    let bytes = line.bytes();
    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1, "one line");
    assert!(bytes.ends_with(b"\n") && bytes.starts_with(b"[WIN-CLOSE] x"));
}
