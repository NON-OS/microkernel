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

//! Nesting is held to a depth the parser and the pack reader both stay
//! well inside of. A page of a few kilobytes of `>` or `[` once nested a
//! frame per byte and ran the parser off its stack, and so did a pack of
//! nested quotes; past the depth a page reads flat and a pack reads as
//! damaged.

use nonos_docs_core::pack::{put_blocks, Cursor};
use nonos_docs_core::{parse, Block, Inline};

/// How deeply `blocks` nest quotes.
fn quotes(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|b| match b {
            Block::Quote(inner) => 1 + quotes(inner),
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

/// How deeply `spans` nest links.
fn links(spans: &[Inline]) -> usize {
    spans
        .iter()
        .map(|s| match s {
            Inline::Link { text, .. } => 1 + links(text),
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn deep_quotes_read_flat_past_the_limit() {
    let page = ">".repeat(30_000) + " x\n";
    let b = parse(&page);
    let depth = quotes(&b);
    assert!((1..=32).contains(&depth), "quotes nest {depth} deep");
    let mut out = Vec::new();
    put_blocks(&mut out, &b);
    assert_eq!(Cursor::new(&out).blocks(), Some(b));
}

#[test]
fn deep_links_read_as_text_past_the_limit() {
    let page = "[".repeat(30_000) + "x" + &"](y)".repeat(30_000);
    let b = parse(&page);
    let Some(Block::Paragraph(spans)) = b.first() else { panic!("no paragraph: {b:?}") };
    let depth = links(spans);
    assert!((1..=32).contains(&depth), "links nest {depth} deep");
}

#[test]
fn a_few_nested_quotes_still_nest() {
    assert_eq!(quotes(&parse("> > > three\n")), 3);
}

#[test]
fn a_pack_of_nested_quotes_reads_as_damaged() {
    // One quote holding one quote, a hundred thousand deep.
    let mut buf = Vec::new();
    for _ in 0..100_000 {
        buf.extend_from_slice(&[1, 5]);
    }
    buf.push(0);
    assert_eq!(Cursor::new(&buf).blocks(), None);
}
