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

//! Lists: `-`, `*` or `+` items, and numbered items. A line indented past
//! the marker continues the item; indented blocks under it nest.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::{Block, ListItem};
use crate::inline::inline_at;

/// The list marker on a line: its number for an ordered item, and the
/// column the item text starts at.
pub(super) fn marker(line: &str) -> Option<(Option<u32>, usize)> {
    let indent = line.len() - line.trim_start().len();
    let t = &line[indent..];
    if t.len() >= 2 && matches!(t.as_bytes()[0], b'-' | b'*' | b'+') && t.as_bytes()[1] == b' ' {
        return Some((None, indent + 2));
    }
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 && digits < 10 && t[digits..].starts_with(". ") {
        return Some((t[..digits].parse().ok(), indent + digits + 2));
    }
    None
}

/// A list from line `i`; returns the line after it.
pub(super) fn list(lines: &[&str], mut i: usize, depth: usize, out: &mut Vec<Block>) -> usize {
    let indent = lines[i].len() - lines[i].trim_start().len();
    let (start, _) = marker(lines[i]).unwrap_or((None, 0));
    let mut items = Vec::new();
    while i < lines.len() {
        let line = lines[i];
        let here = line.len() - line.trim_start().len();
        let Some((_, col)) = marker(line).filter(|_| here == indent) else { break };
        let mut text = String::from(line[col..].trim());
        let mut body: Vec<&str> = Vec::new();
        i += 1;
        while i < lines.len() {
            let l = lines[i];
            let lead = l.len() - l.trim_start().len();
            if l.trim().is_empty() {
                let more = lines
                    .get(i + 1)
                    .map(|n| n.len() - n.trim_start().len() > indent)
                    .unwrap_or(false);
                if !more {
                    break;
                }
                body.push("");
            } else if lead <= indent {
                break;
            } else if body.is_empty() && marker(l).is_none() && !l.trim_start().starts_with("```") {
                text.push(' ');
                text.push_str(l.trim());
            } else {
                body.push(past(l, lead, col));
            }
            i += 1;
        }
        let children = super::parse_lines(&body, depth + 1);
        items.push(ListItem { text: inline_at(&text, depth + 1), children });
        if i < lines.len() && lines[i].trim().is_empty() {
            let next = lines.get(i + 1).copied().unwrap_or("");
            let lead = next.len() - next.trim_start().len();
            if lead == indent && marker(next).is_some() {
                i += 1;
            }
        }
    }
    out.push(Block::List { start, items });
    i
}

/// `l` from column `col`, or from its text when that begins before it. A
/// column inside one wide blank takes the blank whole.
fn past(l: &str, lead: usize, col: usize) -> &str {
    let at = (lead.min(col)..lead).find(|&i| l.is_char_boundary(i)).unwrap_or(lead);
    &l[at..]
}
