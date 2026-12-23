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

//! A row that ends in a list, laid out for a screen: broken after a comma or
//! a semicolon, never inside a name, each further line under the first name.

use alloc::vec;
use alloc::vec::Vec;

/// The least room the list keeps beside its columns. With less it starts on a
/// line of its own.
const BESIDE: usize = 24;
/// How far in the list stands then.
const BELOW: usize = 6;

/// `line` as lines of at most `cols` characters. The list starts at character
/// `at`; everything before it is a column and stays as it is. A line that has
/// text running through `at` has no list there and is left whole.
pub fn hang(line: &[u8], at: usize, cols: usize) -> Vec<Vec<u8>> {
    let listed = at < line.len() && (at == 0 || line[at - 1] == b' ');
    if line.len() <= cols || !listed {
        return vec![Vec::from(line)];
    }
    let (head, list) = line.split_at(at);
    let names = parts(list);
    let widest = names.iter().map(|n| n.len()).max().unwrap_or(0);
    let beside = cols >= at + widest.max(BESIDE);
    let indent = if beside { at } else { BELOW.min(cols.saturating_sub(widest)) };
    let mut out = Vec::new();
    let mut now = Vec::from(head);
    if !beside {
        out.push(Vec::from(now.trim_ascii_end()));
        now = vec![b' '; indent];
    }
    for name in names {
        let bare = now.len() <= indent;
        if !bare && now.len() + 1 + name.len() > cols {
            out.push(core::mem::replace(&mut now, vec![b' '; indent]));
        } else if !bare {
            now.push(b' ');
        }
        now.extend_from_slice(name);
    }
    out.push(now);
    out
}

/// The names of `list`, each with the comma or semicolon after it.
fn parts(list: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut from = 0;
    for i in 1..list.len() {
        if list[i] == b' ' && matches!(list[i - 1], b',' | b';') {
            out.push(&list[from..i]);
            from = i + 1;
        }
    }
    out.push(&list[from..]);
    out
}
