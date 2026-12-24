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

//! Inline spans: code, strong, emphasis, links and backslash escapes. An
//! image `![alt](src)` reads as its alt text, `<a id="x"></a>` is an anchor
//! and `<br>` a space. A marker with no closing partner stays as text, and
//! so does any other `<...>`, which the pages use for placeholders.

use alloc::string::String;
use alloc::vec::Vec;

use crate::block::{Inline, MAX_NEST};

mod parts;

use parts::{html, link_parts};

/// Parse one run of inline Markdown.
pub fn parse_inline(src: &str) -> Vec<Inline> {
    inline_at(src, 0)
}

/// The spans of `src`, nested `depth` deep in blocks and spans; past
/// MAX_NEST emphasis and links read as their text.
pub(crate) fn inline_at(src: &str, depth: usize) -> Vec<Inline> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'\\' && i + 1 < b.len() && b[i + 1].is_ascii_punctuation() {
            text.push(b[i + 1] as char);
            i += 2;
            continue;
        }
        if let Some((span, next)) = span_at(src, i, depth) {
            flush(&mut text, &mut out);
            if let Some(s) = span {
                out.push(s);
            }
            i = next;
            continue;
        }
        let ch = src[i..].chars().next().unwrap_or('\u{fffd}');
        text.push(ch);
        i += ch.len_utf8();
    }
    flush(&mut text, &mut out);
    out
}

fn flush(text: &mut String, out: &mut Vec<Inline>) {
    if !text.is_empty() {
        out.push(Inline::Text(core::mem::take(text)));
    }
}

/// The span that starts at byte `i`, if any, and the byte after it.
fn span_at(src: &str, i: usize, depth: usize) -> Option<(Option<Inline>, usize)> {
    let b = src.as_bytes();
    if depth >= MAX_NEST && matches!(b[i], b'*' | b'_' | b'[') {
        return None;
    }
    match b[i] {
        b'`' => {
            let ticks = b[i..].iter().take_while(|&&x| x == b'`').count();
            let fence = &src[i..i + ticks];
            let rest = &src[i + ticks..];
            let end = rest.find(fence)?;
            let code = rest[..end].trim_matches(' ');
            Some((Some(Inline::Code(String::from(code))), i + ticks + end + ticks))
        }
        b'*' | b'_' => {
            let double = i + 1 < b.len() && b[i + 1] == b[i];
            let n = if double { 2 } else { 1 };
            let marker = &src[i..i + n];
            let rest = &src[i + n..];
            if rest.starts_with(' ') || rest.is_empty() {
                return None;
            }
            if b[i] == b'_' && i > 0 && b[i - 1].is_ascii_alphanumeric() {
                return None;
            }
            let end = rest.find(marker)?;
            if end == 0 || rest.as_bytes()[end - 1] == b' ' {
                return None;
            }
            let inner = inline_at(&rest[..end], depth + 1);
            let span = if double { Inline::Strong(inner) } else { Inline::Emph(inner) };
            Some((Some(span), i + n + end + n))
        }
        b'!' if b.get(i + 1) == Some(&b'[') => {
            let (text, _, next) = link_parts(src, i + 1)?;
            let mut alt = Vec::new();
            if !text.is_empty() {
                alt.push(Inline::Text(String::from(text)));
            }
            Some((alt.pop(), next))
        }
        b'<' => html(&src[i..]).map(|(span, len)| (span, i + len)),
        b'[' => {
            let (text, target, next) = link_parts(src, i)?;
            let span =
                Inline::Link { target: String::from(target), text: inline_at(text, depth + 1) };
            Some((Some(span), next))
        }
        _ => None,
    }
}
