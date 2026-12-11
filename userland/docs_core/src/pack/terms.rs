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

//! The words of a page for the full-text index. A word is a run of letters,
//! digits and `_`, lower-cased, 2 to 32 bytes. A page title word weighs 24,
//! a heading word 4, a body word 1; a fenced code block is not indexed. Each
//! page keeps, per word, its summed weight and the heading whose section
//! weighs most.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::{Block, Inline};

/// The weight of a word of the page title.
pub(crate) const TITLE: u32 = 24;

/// One word of one page: summed weight and best heading (0 for the text
/// before the first heading, else the outline index plus one).
pub(crate) struct Hit {
    pub word: String,
    pub weight: u32,
    pub heading: u32,
}

/// The indexed words of a page, sorted by word.
pub(crate) fn page_words(title: &str, blocks: &[Block]) -> Vec<Hit> {
    let mut acc: Vec<(String, u32, u32, u32)> = Vec::new();
    let mut tally = |text: &str, weight: u32, heading: u32| {
        for w in words(text) {
            match acc.binary_search_by(|e| e.0.as_str().cmp(&w)) {
                Ok(i) => {
                    let e = &mut acc[i];
                    e.1 = e.1.saturating_add(weight);
                    if weight > e.3 {
                        e.2 = heading;
                        e.3 = weight;
                    }
                }
                Err(i) => acc.insert(i, (w, weight, heading, weight)),
            }
        }
    };
    tally(title, TITLE, 0);
    let mut heading = 0u32;
    walk(blocks, &mut heading, &mut tally);
    acc.into_iter().map(|(word, weight, heading, _)| Hit { word, weight, heading }).collect()
}

fn walk(blocks: &[Block], heading: &mut u32, tally: &mut dyn FnMut(&str, u32, u32)) {
    let mut text = String::new();
    for b in blocks {
        text.clear();
        match b {
            Block::Heading { text: t, .. } => {
                *heading += 1;
                Inline::plain(t, &mut text);
                tally(&text, 4, *heading);
            }
            Block::Paragraph(t) => {
                Inline::plain(t, &mut text);
                tally(&text, 1, *heading);
            }
            Block::List { items, .. } => {
                for it in items {
                    text.clear();
                    Inline::plain(&it.text, &mut text);
                    tally(&text, 1, *heading);
                    walk(&it.children, heading, tally);
                }
            }
            Block::Quote(v) => walk(v, heading, tally),
            Block::Table { head, rows } => {
                for cell in head.iter().chain(rows.iter().flatten()) {
                    text.clear();
                    Inline::plain(cell, &mut text);
                    tally(&text, 1, *heading);
                }
            }
            Block::Code { .. } | Block::Rule => {}
        }
    }
}

/// The words of a text, as the index and a query split them.
pub fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| (2..=32).contains(&w.len()))
        .map(|w| w.chars().flat_map(char::to_lowercase).collect())
}
