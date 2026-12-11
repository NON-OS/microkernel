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

//! The words of a run of spans, each with its style, for the wrap.

use alloc::string::String;
use alloc::vec::Vec;

use super::Style;
use crate::block::Inline;

/// The words of the spans, each with its style and whether a space came
/// before it; `pending` carries a trailing space to the next span.
pub(super) fn flatten(
    spans: &[Inline],
    style: Style,
    links: &mut u16,
    pending: &mut bool,
    out: &mut Vec<Word>,
) {
    for s in spans {
        match s {
            Inline::Text(t) => words(t, style, pending, out),
            Inline::Code(t) => words(t, Style { code: true, ..style }, pending, out),
            Inline::Emph(v) => flatten(v, Style { emph: true, ..style }, links, pending, out),
            Inline::Strong(v) => flatten(v, Style { strong: true, ..style }, links, pending, out),
            Inline::Anchor(_) => {}
            Inline::Link { text, .. } => {
                let here = Style { link: Some(*links), ..style };
                *links += 1;
                flatten(text, here, links, pending, out);
            }
        }
    }
}

pub(super) type Word = (String, Style, bool);

fn words(t: &str, style: Style, pending: &mut bool, out: &mut Vec<Word>) {
    let mut space = *pending || t.starts_with(' ');
    for w in t.split(' ').filter(|w| !w.is_empty()) {
        out.push((String::from(w), style, space));
        space = true;
    }
    *pending = if t.trim().is_empty() { space } else { t.ends_with(' ') };
}
