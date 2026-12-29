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

//! Files in the core's box, by the rule the box holds them to: a name of 1
//! to NAME_MAX bytes with no `/`, no `..`, no leading `.` and no control
//! byte, in the one files folder the core is told of (FOLDER). A name the
//! box would refuse is never sent.

/// The longest name the box takes, in bytes.
pub const NAME_MAX: usize = 96;
/// The files folder in the core's box, set once at the core's start.
pub const FOLDER: &str = "/root/files";

/// Whether the box takes `name` as a file's name.
pub fn box_name(name: &str) -> bool {
    (1..=NAME_MAX).contains(&name.len())
        && !name.contains('/')
        && !name.contains("..")
        && !name.starts_with('.')
        && !name.bytes().any(|b| b < 0x20 || b == 0x7f)
}

/// A name the box takes, made from `wanted` (a name the core or a person
/// gave): each byte the box refuses becomes `_`, a leading `.` too, and it
/// is cut to NAME_MAX bytes on a character edge. None when nothing is left.
pub fn safe_name(wanted: &str) -> Option<alloc::string::String> {
    let mut out = alloc::string::String::new();
    for ch in wanted.chars() {
        let bad = ch == '/' || ch.is_control();
        let ch = if bad || (out.is_empty() && ch == '.') { '_' } else { ch };
        if out.len() + ch.len_utf8() > NAME_MAX {
            break;
        }
        out.push(ch);
    }
    while out.contains("..") {
        out = out.replace("..", "._");
    }
    box_name(&out).then_some(out)
}
