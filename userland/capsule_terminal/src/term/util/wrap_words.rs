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

//! A sentence laid out for a screen: broken between words, never inside
//! one, each further line under where the sentence began.

use alloc::vec;
use alloc::vec::Vec;

/// `line` as lines of at most `cols` characters, where they can be. The
/// sentence starts at character `at`; what is before it stays as it is,
/// and each further line starts under it. A word too long for a line has
/// one to itself.
pub fn wrap_words(line: &[u8], at: usize, cols: usize) -> Vec<Vec<u8>> {
    if line.len() <= cols || at >= line.len() || at >= cols {
        return vec![Vec::from(line)];
    }
    let (head, text) = line.split_at(at);
    let mut out = Vec::new();
    let mut now = Vec::from(head);
    for word in text.split(|&b| b == b' ').filter(|w| !w.is_empty()) {
        let bare = now.len() <= at;
        if !bare && now.len() + 1 + word.len() > cols {
            out.push(core::mem::replace(&mut now, vec![b' '; at]));
        } else if !bare {
            now.push(b' ');
        }
        now.extend_from_slice(word);
    }
    out.push(now);
    out
}
