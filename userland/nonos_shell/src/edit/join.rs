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

//! Whether a typed text is a whole command yet, and the one line the shell
//! runs for a text typed over several lines.
//!
//! Enter runs the text only when it is whole: every quote closed, no line
//! ending in `\`, nothing ending in `|`, `&&` or `||`, and every `if`, `for`
//! and `while` closed. Otherwise Enter starts another line, as in every
//! interactive shell. The shell reads one line, so the lines are joined: a
//! `\` and its line end vanish; a line end after `|`, `&&`, `||` or a keyword
//! that opens a block is a space; any other line end is a `;`. A line end
//! inside quotes stays in the quoted text.

use crate::session::parse;
use alloc::vec::Vec;

/// Where a text stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whole {
    /// Ready to run (or to be refused by the shell with its own reason).
    Yes,
    /// A quote is open.
    OpenQuote,
    /// The last line ends in `\`, `|`, `&&` or `||`.
    Continues,
    /// A block is not closed.
    OpenBlock,
}

pub fn whole(text: &[u8]) -> Whole {
    let mut quote: Option<u8> = None;
    for &b in text {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None => {}
        }
    }
    if quote.is_some() {
        return Whole::OpenQuote;
    }
    let trimmed = trim_end(text);
    if trimmed.ends_with(b"\\") || trimmed.ends_with(b"|") || trimmed.ends_with(b"&&") {
        return Whole::Continues;
    }
    match parse(&join(text)) {
        Err(why) if why == b"syntax: a block is not closed" => Whole::OpenBlock,
        _ => Whole::Yes,
    }
}

fn trim_end(s: &[u8]) -> &[u8] {
    let mut n = s.len();
    while n > 0 && matches!(s[n - 1], b' ' | b'\t' | b'\n') {
        n -= 1;
    }
    &s[..n]
}

/// Whether a line end after `before` joins as a space rather than a `;`.
fn joins_as_space(before: &[u8]) -> bool {
    let t = trim_end(before);
    if t.is_empty() || t.ends_with(b"|") || t.ends_with(b"&&") || t.ends_with(b";") {
        return true;
    }
    let word_start =
        t.iter().rposition(|b| matches!(b, b' ' | b'\t' | b'\n' | b';')).map_or(0, |i| i + 1);
    matches!(&t[word_start..], b"then" | b"do" | b"else")
}

/// The one line the shell runs for `text`.
pub fn join(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i < text.len() {
        let b = text[i];
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
                out.push(b);
            }
            None if b == b'"' || b == b'\'' => {
                quote = Some(b);
                out.push(b);
            }
            None if b == b'\\' && text.get(i + 1) == Some(&b'\n') => i += 1,
            None if b == b'\n' => {
                if joins_as_space(&out) {
                    out.push(b' ');
                } else {
                    out.extend_from_slice(b"; ");
                }
            }
            None => out.push(b),
        }
        i += 1;
    }
    out
}
