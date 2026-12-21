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

use super::types::{Argv, MAX_ARGS};
use crate::util::is_space;

#[path = "split_operator.rs"]
mod split_operator;

pub use split_operator::operator;

/// Outside quotes these end a word and stand as words of their own, as a
/// POSIX shell reads them: `a>b`, `<f` and `ls|grep x` hold operators.
#[must_use]
pub const fn ends_word(byte: u8) -> bool {
    is_space(byte) || matches!(byte, b'"' | b'\'' | b'<' | b'>' | b'|')
}

pub fn parse(input: &[u8]) -> Argv<'_> {
    let mut out = Argv { argv: [b""; MAX_ARGS], argc: 0, cut: false };
    let mut i = 0;
    while i < input.len() && out.argc < MAX_ARGS {
        while i < input.len() && is_space(input[i]) {
            i += 1;
        }
        if i >= input.len() {
            break;
        }
        // A token wrapped in matching single or double quotes is taken
        // verbatim between the quotes, so arguments may contain spaces
        // (`write notes.txt "hello world"`) and `<`, `>` and `|` stay text
        // (`echo "a>b"`). The slice still points into the input; only the
        // quote bytes are excluded. An unterminated quote runs to end of line.
        if let Some((_, word, next)) = quoted(input, i) {
            out.argv[out.argc] = word;
            i = next;
        } else if let Some((word, end)) = operator(input, i) {
            out.argv[out.argc] = word;
            i = end;
        } else {
            let start = i;
            while i < input.len() && !ends_word(input[i]) {
                i += 1;
            }
            out.argv[out.argc] = &input[start..i];
        }
        out.argc += 1;
    }
    // Words left over are never dropped quietly: the caller refuses the line.
    out.cut = input[i.min(input.len())..].iter().any(|&b| !is_space(b));
    out
}

/// The quoted text that starts at `at`, when a quote starts there: the quote
/// byte, the text between the quotes, and where reading goes on after the
/// closing one. An unterminated quote runs to the end of the input.
#[must_use]
pub fn quoted(input: &[u8], at: usize) -> Option<(u8, &[u8], usize)> {
    let quote = *input.get(at).filter(|&&b| b == b'"' || b == b'\'')?;
    let rest = input.get(at.checked_add(1)?..)?;
    match rest.iter().position(|&b| b == quote) {
        Some(n) => Some((quote, rest.get(..n)?, at.checked_add(n)?.checked_add(2)?)),
        None => Some((quote, rest, input.len())),
    }
}
