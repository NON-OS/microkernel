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

//! HTML anchors: `<a id="name"></a>` spans a page places where no heading
//! is, such as each term of a glossary.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::{Block, Inline};

/// The HTML anchors of a page, each with the index of its top-level block.
pub fn anchors(blocks: &[Block]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (i, b) in blocks.iter().enumerate() {
        each_span(b, &mut |s| {
            if let Inline::Anchor(name) = s {
                out.push((name.clone(), i));
            }
        });
    }
    out
}

fn each_span(b: &Block, f: &mut dyn FnMut(&Inline)) {
    match b {
        Block::Heading { text, .. } | Block::Paragraph(text) => {
            text.iter().for_each(|s| deep(s, f))
        }
        Block::List { items, .. } => {
            for it in items {
                it.text.iter().for_each(|s| deep(s, f));
                it.children.iter().for_each(|c| each_span(c, f));
            }
        }
        Block::Quote(v) => v.iter().for_each(|c| each_span(c, f)),
        Block::Table { head, rows } => {
            head.iter().chain(rows.iter().flatten()).flatten().for_each(|s| deep(s, f));
        }
        Block::Code { .. } | Block::Rule => {}
    }
}

fn deep(s: &Inline, f: &mut dyn FnMut(&Inline)) {
    f(s);
    if let Inline::Emph(v) | Inline::Strong(v) | Inline::Link { text: v, .. } = s {
        v.iter().for_each(|x| deep(x, f));
    }
}
