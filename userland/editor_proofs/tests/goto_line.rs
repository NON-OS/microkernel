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
//! Go to line, on a host as its module asks: line n lands on the first byte
//! after the (n-1)th newline, line 0 and 1 on the start, a line past the end
//! on the start of the last line, and the prompt takes digits alone, a
//! number too large to hold meaning the end.

#[path = "../../capsule_text_editor/src/editor/goto_line.rs"]
mod goto_line;

use goto_line::{offset_of_line, parse_line_number};

#[test]
fn each_line_lands_on_its_first_byte() {
    for buf in [&b""[..], b"one", b"a\nbb\n\nccc", b"\n\n", b"x\n", b"\xc3\xa9\nend"] {
        let lines = buf.iter().filter(|&&b| b == b'\n').count() + 1;
        for n in 1..=lines {
            let at = offset_of_line(buf, n);
            let before = buf[..at].iter().filter(|&&b| b == b'\n').count();
            assert_eq!(before, n - 1, "line {n} of {buf:?}");
            assert!(at == 0 || buf[at - 1] == b'\n', "line {n} starts a line");
        }
        let last = offset_of_line(buf, lines);
        for past in [lines + 1, lines + 9, usize::MAX] {
            assert_eq!(offset_of_line(buf, past), last, "line {past} is the last line");
        }
        assert_eq!(offset_of_line(buf, 0), 0, "line 0 is the first");
    }
}

#[test]
fn the_prompt_takes_digits_alone() {
    assert_eq!(parse_line_number(b"12"), Some(12));
    assert_eq!(parse_line_number(b"007"), Some(7));
    assert_eq!(parse_line_number(b"99999999999999999999999"), Some(usize::MAX));
    for bad in [&b""[..], b"12a", b" 1", b"-1", b"+3", b"1.5", b"\xd9\xa3"] {
        assert_eq!(parse_line_number(bad), None, "{bad:?}");
    }
}
