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

//! The two inline forms that read ahead: a link `[text](target)` and the
//! HTML a page may carry, an anchor or a line break.

use alloc::string::String;

use crate::block::Inline;

/// `[text](target)` at byte `i`: the text, the target and the byte after.
pub(super) fn link_parts(src: &str, i: usize) -> Option<(&str, &str, usize)> {
    let b = src.as_bytes();
    let mut depth = 0usize;
    let mut j = i;
    while j < b.len() {
        match b[j] {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        j += 1;
    }
    if j >= b.len() || b.get(j + 1) != Some(&b'(') {
        return None;
    }
    let close = src[j + 2..].find(')')? + j + 2;
    let target = src[j + 2..close].split(' ').next().unwrap_or("");
    Some((&src[i + 1..j], target, close + 1))
}

/// An anchor or a line break at the start of `s`, and its length.
pub(super) fn html(s: &str) -> Option<(Option<Inline>, usize)> {
    for br in ["<br>", "<br/>", "<br />"] {
        if s.starts_with(br) {
            return Some((Some(Inline::Text(String::from(" "))), br.len()));
        }
    }
    let rest = s.strip_prefix("<a ")?;
    let close = rest.find("</a>")?;
    let tag = &rest[..close];
    let attr = ["id=\"", "name=\""].iter().find_map(|a| tag.find(a).map(|p| p + a.len()))?;
    let end = tag[attr..].find('"')? + attr;
    if tag[end + 1..].trim() != ">" {
        return None;
    }
    Some((Some(Inline::Anchor(String::from(&tag[attr..end]))), 3 + close + 4))
}
