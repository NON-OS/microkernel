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

//! Walks over a block tree at pack time: the page title, and each link
//! target in reading order.

use alloc::string::String;

use crate::block::{Block, Inline};

/// The first level 1 heading, else the path.
pub(super) fn title(path: &str, blocks: &[Block]) -> String {
    for b in blocks {
        if let Block::Heading { level: 1, text } = b {
            let mut s = String::new();
            Inline::plain(text, &mut s);
            return s;
        }
    }
    String::from(path)
}

pub(super) fn each_link(blocks: &mut [Block], f: &mut dyn FnMut(&mut String)) {
    for b in blocks {
        match b {
            Block::Heading { text, .. } | Block::Paragraph(text) => spans(text, f),
            Block::List { items, .. } => {
                for it in items {
                    spans(&mut it.text, f);
                    each_link(&mut it.children, f);
                }
            }
            Block::Quote(v) => each_link(v, f),
            Block::Table { head, rows } => {
                head.iter_mut().chain(rows.iter_mut().flatten()).for_each(|c| spans(c, f));
            }
            Block::Code { .. } | Block::Rule => {}
        }
    }
}

fn spans(v: &mut [Inline], f: &mut dyn FnMut(&mut String)) {
    for s in v {
        match s {
            Inline::Emph(v) | Inline::Strong(v) => spans(v, f),
            Inline::Link { target, text } => {
                f(target);
                spans(text, f);
            }
            Inline::Text(_) | Inline::Code(_) | Inline::Anchor(_) => {}
        }
    }
}
