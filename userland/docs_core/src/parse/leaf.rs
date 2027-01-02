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

//! The blocks that one line, or one fence, decides: fenced code, a heading,
//! a rule.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::Block;
use crate::inline::parse_inline;

pub(super) fn fence_of(t: &str) -> Option<&str> {
    ["```", "~~~"].into_iter().find(|f| t.starts_with(f))
}

/// A fenced block from line `i`; returns the line after the closing fence.
pub(super) fn code(lines: &[&str], i: usize, fence: &str, out: &mut Vec<Block>) -> usize {
    let lang =
        String::from(lines[i].trim_start()[fence.len()..].trim().split(' ').next().unwrap_or(""));
    let indent = lines[i].len() - lines[i].trim_start().len();
    let mut text = String::new();
    let mut j = i + 1;
    while j < lines.len() && !lines[j].trim_start().starts_with(fence) {
        let l = lines[j];
        text.push_str(&l[set_in(l, indent)..]);
        text.push('\n');
        j += 1;
    }
    out.push(Block::Code { lang, text });
    j + 1
}

/// How much of the leading whitespace of `l` a code line gives up to the
/// set-in of its fence, `indent` bytes: whole characters only, as a space
/// may be wider than a byte.
fn set_in(l: &str, indent: usize) -> usize {
    let lead = &l[..l.len() - l.trim_start().len()];
    let mut cut = 0;
    for c in lead.chars() {
        if cut + c.len_utf8() > indent {
            break;
        }
        cut += c.len_utf8();
    }
    cut
}

pub(super) fn heading(t: &str) -> Option<Block> {
    let level = t.bytes().take_while(|&c| c == b'#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &t[level..];
    if !rest.is_empty() && !rest.starts_with(' ') {
        return None;
    }
    let text = rest.trim().trim_end_matches('#').trim_end();
    Some(Block::Heading { level: level as u8, text: parse_inline(text) })
}

pub(super) fn is_rule(t: &str) -> bool {
    let t = t.trim_end();
    let Some(c) = t.chars().next() else { return false };
    matches!(c, '-' | '*' | '_')
        && t.chars().filter(|&x| x == c).count() >= 3
        && t.chars().all(|x| x == c || x == ' ')
}
