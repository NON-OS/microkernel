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

use super::canvas::Canvas;
use super::ink::{latin1, put, width, Style};
use super::wrap::wrap;

/// `text` from (x, y) on as many lines as it needs to stay within `room`;
/// returns the y below the last.
pub fn flow(
    cv: &mut Canvas,
    (x, y): (u32, u32),
    room: u32,
    text: &str,
    how: Style,
    color: u32,
) -> u32 {
    let l = cv.l;
    let mut y = y;
    for line in wrap(text, room, |s| width(&l, s, how)) {
        put(cv, x, y, &line, how, color);
        y += how.step(&l);
    }
    y
}

/// `text` in the content column at the left edge of the screen.
pub fn say(cv: &mut Canvas, y: u32, text: &[u8], how: Style, color: u32) -> u32 {
    let l = cv.l;
    flow(cv, (l.col_x, y), l.col_w, &latin1(text), how, color)
}

/// Each of `texts` as a hint of its own, one under another.
pub fn hints(cv: &mut Canvas, y: u32, texts: &[&[u8]], color: u32) -> u32 {
    texts.iter().fold(y, |y, text| say(cv, y, text, Style::Hint, color))
}
