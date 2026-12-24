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

//! The string literals of a Rust source, read as the compiler reads them:
//! escapes, raw strings, strings over several lines and a quote in a char
//! literal neither end a string nor start one, and comments are skipped.
//! Pure, so `baked_trust_proofs` tests it alone.

/// The content of each string literal of `text` that is a name in form:
/// lowercase letters, digits, `.`, `-` and `_`. A literal left open at
/// the end counts, so a source cut short hides nothing.
pub(crate) fn literals(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        // A raw string opens with r, br or cr; any other letter before r
        // makes it part of a name.
        let before = |k: usize| i.checked_sub(k).and_then(|j| b.get(j));
        let word = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_');
        let prefix = matches!(before(1), Some(b'b' | b'c')) && !word(before(2));
        let ident = word(before(1)) && !prefix;
        let hashes = b[i + 1..].iter().take_while(|&&h| h == b'#').count();
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            i = find(b, i, b"\n").map_or(b.len(), |e| e + 1);
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i = comment_end(b, i + 2);
        } else if c == b'\'' {
            i = char_end(b, i);
        } else if c == b'r' && !ident && b.get(i + 1 + hashes) == Some(&b'"') {
            let start = i + 2 + hashes;
            let close = [b"\"".as_slice(), &vec![b'#'; hashes]].concat();
            let end = find(b, start, &close);
            push(&mut out, &text[start..end.unwrap_or(b.len())]);
            i = end.map_or(b.len(), |e| e + close.len());
        } else if c == b'"' {
            let mut j = i + 1;
            while let Some(&d) = b.get(j) {
                match d {
                    b'\\' => j += 2,
                    b'"' => break,
                    _ => j += 1,
                }
            }
            push(&mut out, &text[i + 1..j.min(b.len())]);
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

// Past the char literal that opens at `i`, or past the quote of a lifetime.
fn char_end(b: &[u8], i: usize) -> usize {
    // An escape ends at the first quote past its backslash and the byte
    // after it; a char of one byte at once; a wider one within its four.
    let (from, within) = match b.get(i + 1) {
        Some(b'\\') => (i + 3, 10),
        Some(&x) if x >= 0x80 => (i + 2, 4),
        Some(_) => (i + 2, 1),
        None => return b.len(),
    };
    let rest = b.get(from..).unwrap_or(&[]);
    match rest.iter().take(within).position(|&q| q == b'\'') {
        Some(p) => from + p + 1,
        None => i + 1,
    }
}

// Past the block comment whose body starts at `from`; they nest.
fn comment_end(b: &[u8], from: usize) -> usize {
    let (mut depth, mut i) = (1usize, from);
    while i < b.len() {
        match (b[i], b.get(i + 1)) {
            (b'/', Some(b'*')) => (depth, i) = (depth + 1, i + 2),
            (b'*', Some(b'/')) if depth == 1 => return i + 2,
            (b'*', Some(b'/')) => (depth, i) = (depth - 1, i + 2),
            _ => i += 1,
        }
    }
    b.len()
}

// The index of the first `pat` at or after `from`.
fn find(b: &[u8], from: usize, pat: &[u8]) -> Option<usize> {
    let at = b.get(from..).and_then(|r| r.windows(pat.len()).position(|w| w == pat));
    at.map(|p| from + p)
}

fn push(out: &mut Vec<String>, s: &str) {
    let name = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_".contains(&b);
    if !s.is_empty() && s.bytes().all(name) {
        out.push(s.to_string());
    }
}
