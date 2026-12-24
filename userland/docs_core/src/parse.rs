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

//! The block parser: one pass over the lines of a page. It reads the subset
//! of CommonMark and GitHub tables that the pages under `docs/` use:
//! headings, paragraphs, fenced code, lists, quotes, tables, rules. An HTML
//! comment is dropped; any other HTML line reads as paragraph text.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::{Block, MAX_NEST};
use crate::inline::inline_at;

mod leaf;
mod list;
mod table;

use leaf::{code, fence_of, heading, is_rule};

/// Parse a whole page into blocks.
pub fn parse(src: &str) -> Vec<Block> {
    let lines: Vec<&str> = src.lines().collect();
    parse_lines(&lines, 0)
}

/// The blocks of `lines`, nested `depth` deep in quotes and lists.
pub(crate) fn parse_lines(lines: &[&str], depth: usize) -> Vec<Block> {
    let deep = depth >= MAX_NEST;
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim_start();
        if t.is_empty() {
            i += 1;
        } else if t.starts_with("<!--") {
            while i < lines.len() && !lines[i].contains("-->") {
                i += 1;
            }
            i += 1;
        } else if let Some(fence) = fence_of(t) {
            i = code(lines, i, fence, &mut out);
        } else if let Some(h) = heading(t) {
            out.push(h);
            i += 1;
        } else if is_rule(t) {
            out.push(Block::Rule);
            i += 1;
        } else if t.starts_with('>') && !deep {
            let mut inner = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                let s = lines[i].trim_start()[1..]
                    .strip_prefix(' ')
                    .unwrap_or(&lines[i].trim_start()[1..]);
                inner.push(s);
                i += 1;
            }
            out.push(Block::Quote(parse_lines(&inner, depth + 1)));
        } else if list::marker(line).is_some() && !deep {
            i = list::list(lines, i, depth, &mut out);
        } else if table::starts(lines, i) {
            i = table::table(lines, i, &mut out);
        } else {
            let mut para = String::new();
            while i < lines.len() && !ends_paragraph(lines, i, para.is_empty()) {
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(lines[i].trim());
                i += 1;
            }
            out.push(Block::Paragraph(inline_at(&para, depth)));
        }
    }
    out
}

fn ends_paragraph(lines: &[&str], i: usize, first: bool) -> bool {
    let t = lines[i].trim_start();
    if first {
        return false;
    }
    t.is_empty()
        || fence_of(t).is_some()
        || heading(t).is_some()
        || is_rule(t)
        || t.starts_with('>')
        || list::marker(lines[i]).is_some()
        || table::starts(lines, i)
}
