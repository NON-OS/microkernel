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

//! A desktop entry's name laid in lines under its mark. A name was cut to the
//! cell's width with no mark, so "Screenshots" showed as "Screens",
//! "budget-2026.ods" as "budget-" and "Holiday photos" as "Holiday" at every
//! Text size, and more of each at the larger ones.
//!
//! A name now breaks at its spaces and after a `-`, `_` or `.`, as a file name
//! reads, into up to `MAX_LINES` lines, each no wider than the room. The grid
//! (grid.rs) makes its columns as wide as the widest piece any name has, so no
//! piece is ever broken inside; one wider than the widest column the grid
//! allows, or a name longer than its lines hold, ends in an ellipsis.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_toolkit::widgets::text;

use super::grid::label_w;

/// The most lines a name takes.
pub(super) const MAX_LINES: usize = 3;

/// Byte ranges of the pieces of `name`: each ends just after a space, `-`,
/// `_` or `.`, or at the name's end.
pub(super) fn pieces(name: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut from = 0;
    let ends = name
        .char_indices()
        .filter(|&(_, c)| matches!(c, ' ' | '-' | '_' | '.'))
        .map(|(i, c)| i + c.len_utf8())
        .chain(core::iter::once(name.len()));
    ends.filter_map(move |end| {
        let piece = (from, end);
        from = end;
        (piece.0 < piece.1).then_some(piece)
    })
}

/// Byte ranges of every line of `name` no wider than `room`, pieces packed
/// greedily, a space a line breaks at left on its end.
pub(super) fn ranges(name: &str, room: u32) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (s, e) in pieces(name) {
        match out.last_mut() {
            Some(line) if label_w(name[line.0..e].trim_end()) <= room => line.1 = e,
            _ => out.push((s, e)),
        }
    }
    out
}

/// The lines a name is drawn in, in a column `room` wide: its lines, the last
/// laid short with an ellipsis when the name runs on past `MAX_LINES`.
pub(super) fn shown(name: &str, room: u32) -> Vec<String> {
    let all = ranges(name, room);
    let mut out: Vec<String> = Vec::new();
    for (i, &(s, e)) in all.iter().take(MAX_LINES).enumerate() {
        let line = match i + 1 == MAX_LINES && all.len() > MAX_LINES {
            true => text::truncate_by(name[s..].trim_end(), room as i32, |t| label_w(t) as i32),
            false => String::from(name[s..e].trim_end()),
        };
        // A piece wider than the widest column: laid short, not spilled.
        out.push(match label_w(&line) > room {
            true => text::truncate_by(&line, room as i32, |t| label_w(t) as i32),
            false => line,
        });
    }
    out
}
