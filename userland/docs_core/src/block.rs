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

//! The block tree one page parses into.

use alloc::string::String;
use alloc::vec::Vec;

/// How deeply quotes, lists, emphasis and links nest. Past it a quote or a
/// list reads as plain paragraphs and a marker as its text: each level is
/// a frame of the parser and of every walk of the tree, and a page of a
/// few kilobytes of `>` or `[` nested deep enough to end the reader.
pub(crate) const MAX_NEST: usize = 32;

/// A span of text inside a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Code(String),
    Emph(Vec<Inline>),
    Strong(Vec<Inline>),
    /// A link: its target exactly as written, and its text.
    Link {
        target: String,
        text: Vec<Inline>,
    },
    /// An HTML anchor `<a id="name"></a>`: a link target that draws nothing.
    Anchor(String),
}

/// One item of a list: its spans and any nested blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    pub text: Vec<Inline>,
    pub children: Vec<Block>,
}

/// A block of a page, in reading order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// A heading of level 1 to 6.
    Heading {
        level: u8,
        text: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    /// A fenced code block: the info word after the fence, and its lines.
    Code {
        lang: String,
        text: String,
    },
    /// A list; `start` is the first number of an ordered list.
    List {
        start: Option<u32>,
        items: Vec<ListItem>,
    },
    Quote(Vec<Block>),
    /// A table: header cells, then rows of cells.
    Table {
        head: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Rule,
}

impl Inline {
    /// The plain text of a span, with markup dropped.
    pub fn plain(spans: &[Inline], out: &mut String) {
        for s in spans {
            match s {
                Inline::Text(t) | Inline::Code(t) => out.push_str(t),
                Inline::Emph(v) | Inline::Strong(v) => Inline::plain(v, out),
                Inline::Link { text, .. } => Inline::plain(text, out),
                Inline::Anchor(_) => {}
            }
        }
    }
}
