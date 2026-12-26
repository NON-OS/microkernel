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

//! Which lines of the kernel's console `log` shows, and the line it says
//! again on serial for each: pure, so the host proofs read the same choice
//! the Terminal makes. A line `log` itself said is never shown again, or each
//! `log` would print the last one's lines once more.

use alloc::vec::Vec;

/// The mark of a line `log` said again on the serial console.
pub const SAID: &[u8] = b"[LOG] ";
/// The newest lines shown when no word is given.
pub const NEWEST: usize = 200;

/// The lines to show: those naming any of `words`, case aside, or with no
/// word the newest `NEWEST`; never an empty one or one `log` said. They are
/// the console the kernel kept, `text`, then each line of the census it keeps
/// whole (`MkBootCensus`) that the console's rolling tail has let go: a long
/// boot pushes the census out of the tail, and `log CENSUS` still reads it.
pub fn shown_with<'a>(text: &'a [u8], census: &'a [u8], words: &[&[u8]]) -> Vec<&'a [u8]> {
    let kept: Vec<&[u8]> = lines(text).collect();
    let lost: Vec<&[u8]> = lines(census).filter(|c| !kept.contains(c)).collect();
    let lines: Vec<&[u8]> = kept
        .into_iter()
        .chain(lost)
        .filter(|l| words.is_empty() || words.iter().any(|w| contains(l, w)))
        .collect();
    let from = if words.is_empty() { lines.len().saturating_sub(NEWEST) } else { 0 };
    lines[from..].to_vec()
}

/// The lines of `text`, without a carriage return, never an empty one or one
/// `log` said.
fn lines(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split(|&b| b == b'\n')
        .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
        .filter(|l| !l.is_empty() && !l.starts_with(SAID))
}

/// `[LOG] <line>` and a newline: what `log` says on serial for a line shown.
pub fn said(line: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(SAID.len() + line.len() + 1);
    out.extend_from_slice(SAID);
    out.extend_from_slice(line);
    out.push(b'\n');
    out
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle))
}
