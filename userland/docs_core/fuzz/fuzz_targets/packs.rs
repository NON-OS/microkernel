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

//! Any bytes as a pack and as an encoded block tree: neither panics, runs
//! on or reads back a tree nested past the reader's depth, and a pack that opens reads every page and
//! answers a search within its pages.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_docs_core::pack::{Cursor, Pack};
use nonos_docs_core::{Block, Inline};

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
    if let Some(tree) = Cursor::new(data).blocks() {
        assert!(depth(&tree) <= MAX_DEPTH, "a tree {} deep read back", depth(&tree));
    }
    if let Some(s) = Cursor::new(data).spans() {
        assert!(spans(&s) <= MAX_DEPTH, "spans {} deep read back", spans(&s));
    }
    let Some(pack) = Pack::open(data) else { return };
    for i in 0..pack.pages.len() {
        if let Some(tree) = pack.blocks(i) {
            assert!(depth(&tree) <= MAX_DEPTH, "page {i} reads {} deep", depth(&tree));
        }
    }
    for s in &pack.sections {
        assert!(s.first + s.count <= pack.pages.len(), "a section past the pages");
    }
    for query in ["a", "the", "e"] {
        for found in pack.search(query, 8) {
            assert!(found.page < pack.pages.len(), "a result past the pages");
        }
    }
    if let Some(p) = pack.pages.first() {
        assert!(pack.find(p.path).is_some());
    }
});
