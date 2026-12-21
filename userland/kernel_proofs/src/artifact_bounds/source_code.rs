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

//! A kernel source with its comments blanked, its string and char literals
//! kept whole, and `r#name` read as `name`: what the token checks read.

use super::tokens::ident;

/// `text` with its comments blanked and `r#name` read as `name`; string
/// and char literals are kept whole, so a `//` inside one is no comment.
pub(super) fn code(text: &str) -> String {
    let (b, mut out, mut i) = (text.as_bytes(), String::with_capacity(text.len()), 0);
    while i < b.len() {
        let rest = &text[i..];
        let skip = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            let mut depth = 0;
            let mut j = 0;
            while j < rest.len() {
                if rest[j..].starts_with("/*") {
                    depth += 1;
                    j += 2;
                } else if rest[j..].starts_with("*/") {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += rest[j..].chars().next().map_or(1, char::len_utf8);
                }
            }
            j
        } else {
            0
        };
        if skip > 0 {
            out.push(' ');
            i += skip;
            continue;
        }
        let raw_name = rest.starts_with("r#") && rest[2..].starts_with(ident);
        if raw_name && !text[..i].ends_with(ident) {
            i += 2;
            continue;
        }
        let lit = literal(rest);
        out.push_str(&rest[..lit]);
        i += lit;
    }
    out
}

/// The length of the token at the start of `rest`: a whole string or char
/// literal, else one char.
fn literal(rest: &str) -> usize {
    let one = rest.chars().next().map_or(1, char::len_utf8);
    let raw = rest.strip_prefix('r').map(|r| r.len() - r.trim_start_matches('#').len());
    if let Some(hashes) = raw.filter(|h| rest[1 + h..].starts_with('"')) {
        let close = format!("\"{}", "#".repeat(hashes));
        return rest[2 + hashes..]
            .find(&close)
            .map_or(rest.len(), |e| 2 + hashes + e + close.len());
    }
    if rest.starts_with('"') {
        let mut escaped = false;
        for (at, c) in rest.char_indices().skip(1) {
            match (escaped, c) {
                (false, '"') => return at + 1,
                (false, '\\') => escaped = true,
                _ => escaped = false,
            }
        }
        return rest.len();
    }
    let quoted = rest.strip_prefix('\'').and_then(|r| r.find('\'').filter(|e| *e <= 4));
    quoted
        .filter(|_| !rest[1..].starts_with(ident) || rest[2..].starts_with('\''))
        .map_or(one, |e| e + 2)
}
