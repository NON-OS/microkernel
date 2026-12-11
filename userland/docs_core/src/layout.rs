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

//! The wrap of inline spans into lines no wider than a limit. The renderer
//! gives the measure of a word in its style, so the same wrap serves a
//! proportional face on screen and a fixed cell width in tests. A break
//! falls at a space; a word wider than the whole line breaks between
//! characters.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::Inline;

mod words;

use words::flatten;

/// How a run is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub code: bool,
    pub emph: bool,
    pub strong: bool,
    /// The index of the link this run belongs to, in order of appearance.
    pub link: Option<u16>,
}

/// Text of one style on one line, and where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub style: Style,
    pub x: u32,
}

/// One laid-out line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub runs: Vec<Run>,
    pub width: u32,
}

/// Wrap `spans` into lines no wider than `max`. `measure` gives the width
/// of a string in a style.
pub fn wrap(spans: &[Inline], max: u32, measure: &dyn Fn(&str, Style) -> u32) -> Vec<Line> {
    let mut words = Vec::new();
    let mut links = 0u16;
    let plain = Style { code: false, emph: false, strong: false, link: None };
    let mut pending = false;
    flatten(spans, plain, &mut links, &mut pending, &mut words);
    let mut lines = Vec::new();
    let mut line = Line::default();
    for (word, style, space_before) in words {
        // A space between words is drawn plain: no code box and no link
        // underline runs across it.
        let before =
            Style { code: false, link: None, ..line.runs.last().map_or(style, |r| r.style) };
        let space = if space_before { measure(" ", before) } else { 0 };
        let w = measure(&word, style);
        if line.width > 0 && line.width + space + w > max {
            lines.push(core::mem::take(&mut line));
        } else if line.width > 0 && space > 0 {
            push(&mut line, " ", before, space);
        }
        if w > max {
            for ch in word.chars() {
                let mut buf = [0u8; 4];
                let s = ch.encode_utf8(&mut buf);
                let cw = measure(s, style);
                if line.width > 0 && line.width + cw > max {
                    lines.push(core::mem::take(&mut line));
                }
                push(&mut line, s, style, cw);
            }
        } else {
            push(&mut line, &word, style, w);
        }
    }
    if line.width > 0 || lines.is_empty() {
        lines.push(line);
    }
    lines
}

fn push(line: &mut Line, text: &str, style: Style, w: u32) {
    match line.runs.last_mut() {
        Some(r) if r.style == style => r.text.push_str(text),
        _ => line.runs.push(Run { text: String::from(text), style, x: line.width }),
    }
    line.width += w;
}
