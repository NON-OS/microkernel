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

//! The `[WIN-OPEN]` and `[WIN-FULL]` lines a window leaves on the serial as
//! it opens, with where it was put, and goes in and out of full screen: one line each, the shape a
//! boot row waits for, whatever the label holds.

use crate::shell_window_line::{full_screen, opened};

#[test]
fn an_open_says_its_label_pid_and_window() {
    assert_eq!(
        opened(Some(b"Calculator"), 41, 3, (520, 300)).bytes(),
        b"[WIN-OPEN] Calculator opened: pid 41 window 3 at 520,300
"
    );
    assert_eq!(
        opened(None, 7, 12, (0, 0)).bytes(),
        b"[WIN-OPEN] a window opened: pid 7 window 12 at 0,0\n"
    );
}

#[test]
fn full_screen_says_on_and_off() {
    let on = full_screen(Some(b"Calculator"), 41, 3, true);
    assert_eq!(on.bytes(), b"[WIN-FULL] Calculator full screen on: pid 41 window 3\n");
    let off = full_screen(None, 41, 3, false);
    assert_eq!(off.bytes(), b"[WIN-FULL] a window full screen off: pid 41 window 3\n");
}

#[test]
fn a_label_never_breaks_the_lines() {
    let long = [b'x'; 400];
    for line in [
        opened(Some(b"a\nb"), 1, 2, (u32::MAX, 1)),
        full_screen(Some(&long), u32::MAX, u32::MAX, true),
    ] {
        let bytes = line.bytes();
        assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1, "one line");
        assert!(bytes.ends_with(b"\n") && bytes.starts_with(b"[WIN-"));
    }
}
