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

//! A Markdown page nobody vouched for, the line width chosen by its first
//! byte: the parse, its anchors and outline, and the wrap of every run of
//! spans never panic or run on; the tree nests no deeper than the pack
//! reader reads; no wrapped line is wider than the limit; a
//! page's block tree packs and reads back to itself; and a pack built of
//! the page opens and reads back its page.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_docs_core::pack::{build, put_blocks, Cursor, Pack, PageIn};
use nonos_docs_core::{anchors, outline, parse, wrap, Block, Inline, Style};

/// Eight units a character, so any one character fits a line.
fn measure(s: &str, _: Style) -> u32 {
    s.chars().count() as u32 * 8
}

fn check(spans: &[Inline], max: u32) {
    for line in wrap(spans, max, &measure) {
        assert!(line.width <= max, "a line {} wide under {max}", line.width);
    }
}

fn walk(blocks: &[Block], max: u32) {
    for b in blocks {
        match b {
            Block::Heading { text, .. } | Block::Paragraph(text) => check(text, max),
            Block::List { items, .. } => {
                for item in items {
                    check(&item.text, max);
                    walk(&item.children, max);
                }
            }
            Block::Quote(inner) => walk(inner, max),
            Block::Table { head, rows } => {
                head.iter().chain(rows.iter().flatten()).for_each(|c| check(c, max))
            }
            Block::Code { .. } | Block::Rule => {}
        }
    }
}

/// The reader's depth: block and span lists nest at most twice the
/// parser's 32 levels and four more.
const MAX_DEPTH: usize = 68;

/// How deeply block and span lists nest in `blocks`, counting `blocks`.
fn depth(blocks: &[Block]) -> usize {
    1 + blocks
        .iter()
        .map(|b| match b {
            Block::Heading { text, .. } | Block::Paragraph(text) => spans(text),
            Block::List { items, .. } => {
                items.iter().map(|i| spans(&i.text).max(depth(&i.children))).max().unwrap_or(0)
            }
            Block::Quote(inner) => depth(inner),
            Block::Table { head, rows } => {
                head.iter().chain(rows.iter().flatten()).map(|c| spans(c)).max().unwrap_or(0)
            }
            Block::Code { .. } | Block::Rule => 0,
        })
        .max()
        .unwrap_or(0)
}

fn spans(s: &[Inline]) -> usize {
    1 + s
        .iter()
        .map(|i| match i {
            Inline::Emph(v) | Inline::Strong(v) => spans(v),
            Inline::Link { text, .. } => spans(text),
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

fuzz_target!(|data: &[u8]| {
    let Some((&w, rest)) = data.split_first() else { return };
    let max = 8 + u32::from(w) * 4;
    let src = String::from_utf8_lossy(rest);
    let blocks = parse(&src);
    let _ = anchors(&blocks);
    let _ = outline(&blocks);
    walk(&blocks, max);
    assert!(depth(&blocks) <= MAX_DEPTH, "a page parses {} deep", depth(&blocks));

    let mut packed = Vec::new();
    put_blocks(&mut packed, &blocks);
    assert_eq!(Cursor::new(&packed).blocks().as_ref(), Some(&blocks), "a tree read back changed");

    let page = PageIn { path: "page.md", section: 0, src: &src };
    let (pack, _) = build(&["Section"], &[page], &[], &|_| false);
    let opened = Pack::open(&pack).expect("a built pack opens");
    assert_eq!(opened.pages.len(), 1);
    assert!(opened.blocks(0).is_some(), "a built page does not read back");
    let query: String = src.chars().take(16).collect();
    let _ = opened.search(&query, 8);
});
