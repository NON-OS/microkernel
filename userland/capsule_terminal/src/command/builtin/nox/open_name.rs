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

//! Opening an app by a typed name, kept pure for the host proofs: which
//! label a name picks from the shell list, and the kernel log line each
//! attempt leaves, so a booted run shows where an open stopped. The line
//! never carries what was typed, which could be anything; only the label the
//! shell listed, the count it listed, or the error.

use nonos_app_skeleton::log_line::Line;

/// The kernel log area the lines go under, read with `log TERM-OPEN`.
const AREA: &[u8] = b"TERM-OPEN";

/// The label `verb` names among `rooms` as (kind, label), compared without
/// case, spaces, `-` or `_`. A tool (kind 2) is never picked: the desktop
/// would hand it back here to run. `about` still names the app it named
/// before its tile was called Proofs.
pub fn named<'a>(verb: &[u8], rooms: impl Iterator<Item = (u8, &'a [u8])>) -> Option<&'a [u8]> {
    let verb =
        ALSO.iter().find(|(name, _)| fold(name).eq(fold(verb))).map_or(verb, |&(_, label)| label);
    let mut rooms = rooms;
    let verb = if fold(verb).eq(*b"about") { b"proofs" } else { verb };
    rooms.find(|(kind, label)| *kind != 2 && fold(label).eq(fold(verb))).map(|(_, label)| label)
}

/// Names typed for an app the desktop lists under another label: the
/// Editor calls itself NONOS Docs on its own page.
const ALSO: [(&[u8], &[u8]); 1] = [(b"docs", b"Editor")];

/// What to say for `verb` when it names an app this image does not carry:
/// that it is not here, and which images have it. Tide, the model engine,
/// is a development capsule no release profile enables (capsules.json).
pub fn elsewhere(verb: &[u8]) -> Option<&'static [u8]> {
    let tide: &[u8] = b"tide: not on this image. Tide comes only on a development image built \
        with nonos-capsule-tide; 'qwen' runs a model here";
    fold(verb).eq(fold(b"tide")).then_some(tide)
}

/// A name folded for comparison: lower case, no spaces, `-` or `_`.
fn fold(s: &[u8]) -> impl Iterator<Item = u8> + '_ {
    s.iter().filter(|b| !matches!(b, b' ' | b'-' | b'_')).map(u8::to_ascii_lowercase)
}

/// `[TERM-OPEN] the list failed: <why>`.
pub fn unlisted(why: &[u8]) -> Line {
    Line::new(AREA).text(b"the list failed: ").text(why)
}

/// `[TERM-OPEN] no app by that name among <n> listed`.
pub fn unnamed(listed: usize) -> Line {
    let n = i64::try_from(listed).unwrap_or(i64::MAX);
    Line::new(AREA).text(b"no app by that name among ").num(n).text(b" listed")
}

/// `[TERM-OPEN] <label> opened: <words>` or `<label> not opened: <words>`.
pub fn outcome(label: &[u8], opened: bool, words: &[u8]) -> Line {
    let how: &[u8] = if opened { b" opened: " } else { b" not opened: " };
    Line::new(AREA).text(label).text(how).text(words)
}
