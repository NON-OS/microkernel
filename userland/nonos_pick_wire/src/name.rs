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

//! A plain file name: what a program may suggest for a save and what it is
//! told of a file picked for it. One name of 1 to `NAME_MAX` bytes of UTF-8,
//! never a path: no slash or backslash, no `.` or `..`, no leading dot,
//! and no control or direction-changing character that would make it read
//! as another name.

use super::NAME_MAX;

/// Characters that reorder the text around them.
fn turns(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

pub fn plain_name(name: &[u8]) -> Option<&str> {
    let s = core::str::from_utf8(name).ok()?;
    let ok = !s.is_empty()
        && s.len() <= NAME_MAX
        && !s.starts_with('.')
        && !s.chars().any(|c| c == '/' || c == '\\' || c.is_control() || turns(c));
    ok.then_some(s)
}

/// The last part of `path`, when it is a plain name.
pub fn leaf(path: &str) -> Option<&str> {
    plain_name(path.rsplit('/').next()?.as_bytes())
}

/// A whole path a keep may name: absolute, printable ASCII, at most
/// NAME_MAX bytes as the disk keeps a path, each part a plain name.
pub fn kept_path(path: &[u8]) -> Option<&str> {
    let s = core::str::from_utf8(path).ok()?;
    let rest = s.strip_prefix('/')?;
    let ok = s.len() <= NAME_MAX
        && s.bytes().all(|b| (0x20..0x7f).contains(&b))
        && rest.split('/').all(|part| plain_name(part.as_bytes()).is_some());
    ok.then_some(s)
}
