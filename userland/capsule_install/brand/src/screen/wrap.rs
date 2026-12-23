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

//! Text no wider than the space it is given.

use alloc::string::String;
use alloc::vec::Vec;

/// `s` broken between words into lines no wider than `room`, as `width`
/// measures them. A word wider than the room is cut where it must be, so
/// no part of it is lost.
pub fn wrap(s: &str, room: u32, width: impl Fn(&str) -> u32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in s.split(' ') {
        let kept = line.len();
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
        if width(&line) <= room {
            continue;
        }
        if kept > 0 {
            line.truncate(kept);
            lines.push(core::mem::take(&mut line));
            line.push_str(word);
        }
        while width(&line) > room && line.chars().count() > 1 {
            let mut fits = line.clone();
            while width(&fits) > room && fits.chars().count() > 1 {
                fits.pop();
            }
            let rest = line.split_off(fits.len());
            lines.push(core::mem::replace(&mut line, rest));
        }
    }
    lines.push(line);
    lines
}

/// `s`, or as much of its start as leaves room for an ellipsis.
pub fn cut(s: &str, room: u32, width: impl Fn(&str) -> u32) -> String {
    let mut out = String::from(s);
    if width(&out) <= room {
        return out;
    }
    let mut end = s.len();
    while end > 0 && width(&out) > room {
        end = s[..end].char_indices().last().map_or(0, |(at, _)| at);
        out.truncate(end);
        out.push('…');
    }
    out
}
