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

//! A label and what it stands for, one under another.

use alloc::string::String;

use super::canvas::Canvas;
use super::ink::{put, width, Style};
use super::theme::{FG, HINT};
use super::wrap::wrap;
use crate::ascent;

/// Where the values start, on a canvas `NOTCH` high.
const VALUES: u32 = 270;
/// Between one fact and the next, on the same canvas.
const AIR: u32 = 9;

/// `text` with a capital first letter, which the crates that explain
/// themselves in the middle of a sentence leave small.
pub fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().into_iter().flat_map(char::to_uppercase).chain(chars).collect()
}

/// The parts of `s` and the style of each: a number stands in `Figure`, but
/// not the comma or colon after it.
fn parts(s: &str, how: Style) -> impl Iterator<Item = (&str, Style)> {
    s.split_inclusive(' ').flat_map(move |word| {
        let number = word.starts_with(|c: char| c.is_ascii_digit()) && how == Style::Hint;
        let (figure, rest) = match number {
            true => word.split_at(word.trim_end_matches([' ', ',', ':', ';']).len()),
            false => ("", word),
        };
        [(figure, Style::Figure), (rest, how)]
    })
}

/// `label` and `value` from `y`, the value in as many lines as it needs, all
/// on the baselines of the label; returns the y of the next.
pub fn fact(cv: &mut Canvas, y: u32, label: &str, value: &str, how: Style) -> u32 {
    let l = cv.l;
    let step = Style::Hint.step(&l).max(how.step(&l));
    let (from, room) = (l.col_x + l.px(VALUES), l.col_w.saturating_sub(l.px(VALUES)));
    put(cv, l.col_x, y, &capital(label), Style::Hint, HINT);
    let up = |style: Style| ascent(style.face(), style.px(&l));
    let wide = |s: &str| parts(s, how).map(|(part, style)| width(&l, part, style)).sum();
    let mut y = y;
    for line in wrap(value, room, wide) {
        let mut x = from;
        for (part, style) in parts(&line, how) {
            let top = (y + up(Style::Hint)).saturating_sub(up(style));
            put(cv, x, top, part, style, FG);
            x += width(&l, part, style);
        }
        y += step;
    }
    y + l.px(AIR)
}
