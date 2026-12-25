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

//! A line that leaves the screen for the scrollback keeps its text and no
//! more: the cells past it are dropped and their room given back, so a
//! scrollback of short lines costs what they say, not the screen's width.

use nonos_vt::cell::Cell;
use nonos_vt::line::Line;

fn written(cols: usize, text: &str) -> Line {
    let mut l = Line::new(cols, Cell::BLANK);
    for (i, ch) in text.chars().enumerate() {
        l.cells[i] = Cell { ch, ..Cell::BLANK };
    }
    l
}

#[test]
fn a_trimmed_line_holds_only_its_text() {
    let mut l = written(120, "42");
    assert_eq!(l.cells.capacity(), 120);
    l.trim();
    assert_eq!(l.cells.len(), 2);
    assert_eq!(l.cells.capacity(), 2, "the room past the text is given back");
    assert_eq!(l.cell(1).ch, '2');
    assert_eq!(l.cell(90).ch, ' ', "a cell past the end reads as blank");
}

#[test]
fn a_blank_line_holds_nothing_and_a_wrapped_one_keeps_its_width() {
    let mut blank = written(120, "");
    blank.trim();
    assert_eq!(blank.cells.capacity(), 0);
    let mut wrapped = written(120, "runs on");
    wrapped.wrapped = true;
    wrapped.trim();
    assert_eq!(wrapped.cells.len(), 120, "its spaces run on into the next line");
}

/// The copy a line leaves the screen as is the line trimmed, made at the
/// size it keeps: one vector exactly as long, not one at the screen's
/// width given back afterwards.
#[test]
fn the_kept_copy_is_the_line_trimmed_at_the_size_it_keeps() {
    let mut runs_on = written(120, "runs on");
    runs_on.wrapped = true;
    for line in [written(120, "42"), written(120, ""), written(120, &"x".repeat(120)), runs_on] {
        let kept = line.kept();
        let mut trimmed = line.clone();
        trimmed.trim();
        assert_eq!(kept, trimmed);
        assert_eq!(kept.cells.capacity(), kept.cells.len(), "no room past what it keeps");
        assert_eq!(line.cells.len(), 120, "the line on the screen is left as it was");
    }
}
