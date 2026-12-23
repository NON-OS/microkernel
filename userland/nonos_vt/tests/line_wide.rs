// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A write or a delete over part of a two-column character blanks the
//! other half, and leaves a character it does not touch whole.

use nonos_vt::cell::{attr, Cell};
use nonos_vt::line::Line;

fn ch(c: char) -> Cell {
    Cell { ch: c, ..Cell::BLANK }
}

fn head(c: char) -> Cell {
    Cell { ch: c, attr: attr::WIDE, ..Cell::BLANK }
}

fn tail() -> Cell {
    Cell { ch: ' ', attr: attr::WIDE_TAIL, ..Cell::BLANK }
}

/* a, then a wide character at 1 and 2, then b. */
fn line() -> Line {
    let mut l = Line::new(4, Cell::BLANK);
    l.cells = vec![ch('a'), head('W'), tail(), ch('b')];
    l
}

fn text(l: &Line) -> String {
    l.cells.iter().map(|c| if c.is_tail() { '+' } else { c.ch }).collect()
}

#[test]
fn writing_over_a_head_blanks_its_tail() {
    let mut l = line();
    l.put(1, ch('x'));
    assert_eq!(text(&l), "ax b");
}

#[test]
fn a_pair_over_a_head_blanks_that_tail() {
    let mut l = line();
    l.put_pair(0, head('V'), tail());
    assert_eq!(text(&l), "V+ b");
}

#[test]
fn a_pair_at_the_last_column_is_not_written() {
    let mut l = line();
    l.put_pair(3, head('V'), tail());
    assert_eq!(text(&l), "aW+b");
}

#[test]
fn deleting_before_a_wide_character_keeps_it_whole() {
    let mut l = line();
    l.delete_cells(0, 1, Cell::BLANK);
    assert_eq!(text(&l), "W+b ");
}

#[test]
fn deleting_at_the_end_changes_nothing() {
    let mut l = Line::new(3, Cell::BLANK);
    l.cells = vec![ch('a'), head('W'), tail()];
    l.delete_cells(3, 1, Cell::BLANK);
    assert_eq!(text(&l), "aW+");
}
