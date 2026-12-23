// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A line exactly as wide as the page stays one line, a caret at a line's
//! start or a block's end finds its line, and a click on a line's top edge
//! lands on that line.

use crate::doc::block::Block;
use crate::doc::document::Doc;
use crate::doc::hit::{caret_at, line_for};
use crate::doc::kind::BlockKind;
use crate::doc::linebox::LineBox;
use crate::doc::linebreak::break_block;
use crate::doc::measure::FixedMeasurer;
use crate::doc::page::Page;
use crate::doc::style::RunStyle;

fn block(text: &str) -> Block {
    Block::plain(BlockKind::Paragraph, text, RunStyle::body())
}

/* Half an em of the 16 px body per byte: 8 px. */
const PX: f32 = 8.0;

#[test]
fn text_exactly_as_wide_as_the_line_stays_on_it() {
    let b = block("ab cd");
    assert_eq!(break_block(&b, 0, 5.0 * PX, &FixedMeasurer).len(), 1);
    assert_eq!(break_block(&b, 0, 5.0 * PX - 1.0, &FixedMeasurer).len(), 2);
}

fn line(start: usize, end: usize, y: f32) -> LineBox {
    LineBox { block: 0, start, end, width: 0.0, height: 20.0, ascent: 14.0, y }
}

fn page() -> Page {
    let mut p = Page::new();
    p.lines = vec![line(0, 2, 0.0), line(3, 5, 20.0), line(6, 8, 40.0)];
    p
}

#[test]
fn a_caret_at_a_line_start_or_the_block_end_finds_its_line() {
    let p = page();
    assert_eq!(line_for(&p, 0, 3).map(|l| l.start), Some(3), "the start of a wrapped line");
    assert_eq!(line_for(&p, 0, 8).map(|l| l.start), Some(6), "the end of the block");
}

#[test]
fn a_click_on_a_line_top_lands_on_that_line() {
    let mut doc = Doc::new();
    doc.blocks.push(block("aa bb cc"));
    assert_eq!(caret_at(&page(), &doc, 0.0, 20.0, 400.0, &FixedMeasurer), (0, 3));
}
