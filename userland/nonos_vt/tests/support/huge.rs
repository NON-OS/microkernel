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

//! Huge streams built from repeating one piece of a sequence.

/// A stream of `len` bytes or a little more: `head`, then `body` repeated,
/// then `tail`, so one sequence grows as long as asked.
pub fn huge(head: &[u8], body: &[u8], tail: &[u8], len: usize) -> Vec<u8> {
    let mut out = head.to_vec();
    while out.len() < len {
        out.extend_from_slice(body);
    }
    out.extend_from_slice(tail);
    out
}

/// A name, a head, a body and a tail.
type Sequence = (&'static str, &'static [u8], &'static [u8], &'static [u8]);

/// The sequences a hostile or broken program could make huge.
pub const HUGE: &[Sequence] = &[
    ("csi digits", b"\x1b[", b"9", b"m"),
    ("csi separators", b"\x1b[", b";", b"m"),
    ("csi colons", b"\x1b[38", b":", b"m"),
    ("csi intermediates", b"\x1b[", b" ", b"q"),
    ("csi ignored", b"\x1b[?", b"<", b"h"),
    ("esc intermediates", b"\x1b", b"(", b"B"),
    ("osc payload", b"\x1b]0;", b"t", b"\x07"),
    ("osc unterminated", b"\x1b]2;", b"x", b""),
    ("dcs params", b"\x1bP", b"1;", b"q\x1b\\"),
    ("dcs payload", b"\x1bP+q", b"54", b"\x1b\\"),
    ("apc payload", b"\x1b_", b"a", b"\x1b\\"),
    ("utf-8 continuations", b"\xf0", b"\x80", b""),
    ("combining marks", b"e", b"\xcc\x81", b""),
    ("repeat", b"x", b"\x1b[65535b", b""),
    ("insert lines", b"\x1b[5;20r", b"\x1b[999L\x1b[999M", b"\x1b[r"),
    ("cursor saves", b"", b"\x1b7\x1b[?1049h\x1b8\x1b[?1049l", b""),
    ("title pushes", b"", b"\x1b[22;0t\x1b]0;t\x07", b""),
    ("replies", b"", b"\x1b[6n\x1b[c\x1b]10;?\x07", b""),
    ("marks per line", b"", b"e\xcc\x81\xcc\x82\xcc\x83\xcc\x84\r\n", b""),
];
