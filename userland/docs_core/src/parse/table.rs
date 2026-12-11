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

//! GitHub tables: a header row, a separator row of `-` cells, then rows. A
//! `|` inside a code span or after a backslash stays in its cell.

use alloc::vec::Vec;

use crate::block::{Block, Inline};
use crate::inline::parse_inline;

/// Whether a table starts at line `i`.
pub(super) fn starts(lines: &[&str], i: usize) -> bool {
    let head = lines[i].trim();
    let Some(sep) = lines.get(i + 1) else { return false };
    let sep = sep.trim();
    head.starts_with('|')
        && sep.starts_with('|')
        && sep.contains('-')
        && sep.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// A table from line `i`; returns the line after it.
pub(super) fn table(lines: &[&str], i: usize, out: &mut Vec<Block>) -> usize {
    let head = cells(lines[i]);
    let mut rows = Vec::new();
    let mut j = i + 2;
    while j < lines.len() && lines[j].trim().starts_with('|') {
        rows.push(cells(lines[j]));
        j += 1;
    }
    out.push(Block::Table { head, rows });
    j
}

fn cells(line: &str) -> Vec<Vec<Inline>> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_code = false;
    let b = t.as_bytes();
    let mut k = 0;
    while k < b.len() {
        match b[k] {
            b'\\' => k += 1,
            b'`' => in_code = !in_code,
            b'|' if !in_code => {
                out.push(parse_inline(t[start..k].trim()));
                start = k + 1;
            }
            _ => {}
        }
        k += 1;
    }
    out.push(parse_inline(t[start..].trim()));
    out
}
