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

//! A heading and the text under it.

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::ink::{put, Style};
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::FG;

/// `head` at `y` and `text` under it in `colour`, both as they are given;
/// returns the y of the next.
pub fn section(cv: &mut Canvas, y: u32, head: &str, text: &str, colour: u32) -> u32 {
    let l = cv.l;
    put(cv, l.col_x, y, head, Style::Strong, FG);
    let y = y + Style::Strong.step(&l);
    flow(cv, (l.col_x, y), l.col_w, text, Style::Hint, colour) + l.gap
}
