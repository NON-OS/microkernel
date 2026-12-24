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
//! Words broken into lines for a panel of a given width, at the display's
//! small size.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_toolkit::paint::measure_ttf;

use super::style::small;

/// `text` in lines no wider than `room`, broken at spaces; a word that has
/// no room on a line of its own, such as a name with no space in it, is
/// broken between two characters.
pub fn wrap(text: &str, room: i32) -> Vec<String> {
    let fits = |t: &str| measure_ttf(t, small()) <= room;
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let next =
            if line.is_empty() { String::from(word) } else { alloc::format!("{line} {word}") };
        if fits(&next) {
            line = next;
            continue;
        }
        if !line.is_empty() {
            lines.push(core::mem::take(&mut line));
        }
        for ch in word.chars() {
            line.push(ch);
            if !fits(&line) && line.chars().count() > 1 {
                line.pop();
                lines.push(core::mem::replace(&mut line, String::from(ch)));
            }
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

/// `text` as one line where it fits `room`, kept as it is written; else
/// broken at spaces as `wrap` breaks it.
pub fn lines(text: &str, room: i32) -> Vec<String> {
    if measure_ttf(text, small()) <= room {
        return alloc::vec![String::from(text)];
    }
    wrap(text, room)
}
