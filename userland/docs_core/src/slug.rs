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

//! Heading anchors and the outline of a page. An anchor is the heading text
//! in lower case, with letters, digits, `-` and `_` kept, spaces turned to
//! `-` and every other character dropped: the rule the site generator and
//! the repository host follow, so one link works in both.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::{Block, Inline};

/// The anchor of a heading text.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else if ch == ' ' {
            out.push('-');
        }
    }
    out
}

/// One entry of a page outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub text: String,
    /// The anchor; a repeat of an earlier anchor gains `-1`, `-2` and on.
    pub anchor: String,
    /// The index of the heading in the block list.
    pub block: usize,
}

/// The headings of a page, in order, with unique anchors.
pub fn outline(blocks: &[Block]) -> Vec<Heading> {
    let mut out: Vec<Heading> = Vec::new();
    let mut counts: Vec<(String, usize)> = Vec::new();
    for (i, b) in blocks.iter().enumerate() {
        if let Block::Heading { level, text } = b {
            let mut plain = String::new();
            Inline::plain(text, &mut plain);
            let base = slug(&plain);
            let seen = match counts.iter_mut().find(|(k, _)| *k == base) {
                Some((_, n)) => {
                    *n += 1;
                    *n - 1
                }
                None => {
                    counts.push((base.clone(), 1));
                    0
                }
            };
            let anchor = if seen == 0 { base } else { alloc::format!("{base}-{seen}") };
            out.push(Heading { level: *level, text: plain, anchor, block: i });
        }
    }
    out
}
