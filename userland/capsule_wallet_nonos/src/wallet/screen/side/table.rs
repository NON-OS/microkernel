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

//! A table of the design: a heading row over a white rule, then rows over
//! dark rules. The first column is a name; the others are figures, set in
//! mono and aligned right, or words where a figure is not known. A heading
//! with no room beside the one before it, as in half a screen, takes as many
//! lines as it needs, so two headings never run into each other.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::look::ink::{ROW_LINE, TEXT, UNIT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right, width};
use crate::wallet::look::shapes::rule;

/// A cell: a figure, or words saying why there is none.
pub enum Cell {
    Figure(String),
    Words(&'static str),
}

/// The table from `y`, `w` wide, columns by `weights`; the y under it.
pub fn table(
    fb: &mut PaintBuffer,
    x: u32,
    y: u32,
    w: u32,
    weights: &[u32],
    head: &[&str],
    rows: &[(&str, &[Cell])],
) -> u32 {
    let total: u32 = weights.iter().sum::<u32>().max(1);
    let edges: alloc::vec::Vec<u32> = weights
        .iter()
        .scan(0u32, |acc, k| {
            *acc += k;
            Some(x + w * *acc / total)
        })
        .collect();
    let mut y = y;
    if let Some(first) = head.first() {
        plain(fb, x, y, Kind::Label, first);
    }
    let mut tall = 1;
    for (i, h) in head.iter().enumerate().skip(1) {
        let room = edges[i].saturating_sub(edges[i - 1] + px(12));
        let lines = heading_lines(h, room);
        for (k, l) in lines.iter().enumerate() {
            right(fb, edges[i], y + k as u32 * line(Kind::Label), Kind::Label, l, TEXT);
        }
        tall = tall.max(lines.len() as u32);
    }
    y += tall * line(Kind::Label) + px(10);
    rule(fb, x, y, w, TEXT);
    let row_h = line(Kind::RowMono).max(line(Kind::Label)) + px(20);
    for (name, cells) in rows {
        let top = y + (row_h - line(Kind::Label)) / 2;
        plain(fb, x, top, Kind::Label, name);
        for (i, c) in cells.iter().enumerate() {
            let edge = edges.get(i + 1).copied().unwrap_or(x + w);
            match c {
                Cell::Figure(f) => right(fb, edge, top, Kind::RowMono, f, TEXT),
                Cell::Words(s) => right(fb, edge, top, Kind::Row, s, UNIT),
            }
        }
        y += row_h;
        rule(fb, x, y, w, ROW_LINE);
    }
    y
}

/// `heading` in lines of whole words, each `room` wide where its words allow:
/// one line where it fits.
pub fn heading_lines(heading: &str, room: u32) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = heading.trim();
    while !rest.is_empty() {
        let mut cut = rest.len();
        while width(Kind::Label, &rest[..cut]) > room {
            match rest[..cut].rfind(' ') {
                Some(at) => cut = at,
                None => break,
            }
        }
        out.push(rest[..cut].trim_end());
        rest = rest[cut..].trim_start();
    }
    out
}
