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
//! One file's part of a diff: the `diff --git` header and its hunks.

extern crate alloc;

use alloc::vec::Vec;

use crate::oid::ObjectId;
use crate::tree::Mode;

use super::compact::compact;
use super::hunks::hunks;
use super::lines::{intern, split_lines};
use super::myers::mark;

/// One side of a file in a diff: its mode, its blob id and its bytes.
pub struct Side<'a> {
    pub mode: Mode,
    pub id: ObjectId,
    pub content: &'a [u8],
}

/// How many hex digits an abbreviated id shows (git's minimum, `core.abbrev`).
pub const ABBREV: usize = 7;

/// How far git looks for a NUL to call content binary (`buffer_is_binary`).
const BINARY_PROBE: usize = 8000;

/// Append the diff of `path` from `old` to `new`; a missing side is a file
/// added or deleted. Nothing is appended when the two are the same. With git's
/// defaults, including its indent heuristic.
pub fn file_diff(out: &mut Vec<u8>, path: &[u8], old: Option<&Side<'_>>, new: Option<&Side<'_>>) {
    file_diff_with(out, path, old, new, true)
}

/// `file_diff`, with the indent heuristic on or off (`diff.indentHeuristic`).
pub fn file_diff_with(
    out: &mut Vec<u8>,
    path: &[u8],
    old: Option<&Side<'_>>,
    new: Option<&Side<'_>>,
    heuristic: bool,
) {
    file_diff_opts(out, path, old, new, Options { heuristic, histogram: false });
}

/// How a diff is made.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// `diff.indentHeuristic`.
    pub heuristic: bool,
    /// `diff.algorithm=histogram` in place of Myers.
    pub histogram: bool,
}

/// `file_diff` with every choice given.
pub fn file_diff_opts(
    out: &mut Vec<u8>,
    path: &[u8],
    old: Option<&Side<'_>>,
    new: Option<&Side<'_>>,
    opts: Options,
) {
    let heuristic = opts.heuristic;
    if let (Some(o), Some(n)) = (old, new) {
        if o.id == n.id && o.mode == n.mode {
            return;
        }
    }
    let a = prefixed(b"a/", path);
    let b = prefixed(b"b/", path);
    out.extend_from_slice(b"diff --git ");
    quoted(out, &a);
    out.push(b' ');
    quoted(out, &b);
    out.push(b'\n');
    match (old, new) {
        (None, Some(n)) => {
            out.extend_from_slice(b"new file mode ");
            out.extend_from_slice(n.mode.as_bytes());
            out.push(b'\n');
        }
        (Some(o), None) => {
            out.extend_from_slice(b"deleted file mode ");
            out.extend_from_slice(o.mode.as_bytes());
            out.push(b'\n');
        }
        (Some(o), Some(n)) if o.mode != n.mode => {
            out.extend_from_slice(b"old mode ");
            out.extend_from_slice(o.mode.as_bytes());
            out.extend_from_slice(b"\nnew mode ");
            out.extend_from_slice(n.mode.as_bytes());
            out.push(b'\n');
        }
        _ => {}
    }
    let old_id = old.map(|s| s.id);
    let new_id = new.map(|s| s.id);
    if old_id == new_id {
        // A mode change alone has no index line and no hunks.
        return;
    }
    out.extend_from_slice(b"index ");
    abbrev(out, old_id);
    out.extend_from_slice(b"..");
    abbrev(out, new_id);
    if let (Some(o), Some(n)) = (old, new) {
        if o.mode == n.mode {
            out.push(b' ');
            out.extend_from_slice(o.mode.as_bytes());
        }
    }
    out.push(b'\n');

    let old_bytes = old.map(|s| s.content).unwrap_or(b"");
    let new_bytes = new.map(|s| s.content).unwrap_or(b"");
    let from: &[u8] = if old.is_some() { &a } else { b"/dev/null" };
    let to: &[u8] = if new.is_some() { &b } else { b"/dev/null" };
    if is_binary(old_bytes) || is_binary(new_bytes) {
        out.extend_from_slice(b"Binary files ");
        quoted(out, from);
        out.extend_from_slice(b" and ");
        quoted(out, to);
        out.extend_from_slice(b" differ\n");
        return;
    }
    let old_lines = split_lines(old_bytes);
    let new_lines = split_lines(new_bytes);
    let Some((ra, rb)) = marks(&old_lines, &new_lines, heuristic, opts.histogram) else {
        out.extend_from_slice(b"(the diff could not be made: too many colliding lines)\n");
        return;
    };
    let mut body = Vec::new();
    hunks(&old_lines, &new_lines, &ra, &rb, &mut body);
    if body.is_empty() {
        // An empty file added or removed: the header says it all.
        return;
    }
    // git ends a name holding a space with a tab, so the line cannot be read
    // as running on into something else (diff.c, `name_a_tab`); never
    // /dev/null.
    let tab = path.contains(&b' ');
    out.extend_from_slice(b"--- ");
    quoted(out, from);
    if tab && old.is_some() {
        out.push(b'\t');
    }
    out.extend_from_slice(b"\n+++ ");
    quoted(out, to);
    if tab && new.is_some() {
        out.push(b'\t');
    }
    out.push(b'\n');
    out.extend_from_slice(&body);
}

/// The removed and added marks for two line lists, compacted as git does;
/// None only when the histogram diff gives up, as xdiff's does.
pub(crate) fn marks(
    old_lines: &[&[u8]],
    new_lines: &[&[u8]],
    heuristic: bool,
    histogram: bool,
) -> Option<(Vec<bool>, Vec<bool>)> {
    let (ia, ib) = intern(old_lines, new_lines);
    let (mut ra, mut rb) =
        if histogram { super::histogram::mark(&ia, &ib).ok()? } else { mark(&ia, &ib) };
    let (old_text, new_text) =
        if heuristic { (Some(old_lines), Some(new_lines)) } else { (None, None) };
    compact(&ia, &mut ra, &ib, &mut rb, old_text, histogram);
    compact(&ib, &mut rb, &ia, &mut ra, new_text, histogram);
    Some((ra, rb))
}

fn prefixed(prefix: &[u8], path: &[u8]) -> Vec<u8> {
    let mut out = Vec::from(prefix);
    out.extend_from_slice(path);
    out
}

fn abbrev(out: &mut Vec<u8>, id: Option<ObjectId>) {
    match id {
        Some(id) => out.extend_from_slice(&id.to_hex().as_bytes()[..ABBREV]),
        None => out.extend_from_slice(&[b'0'; ABBREV]),
    }
}

fn is_binary(content: &[u8]) -> bool {
    content[..content.len().min(BINARY_PROBE)].contains(&0)
}

/// A path as git prints it with `core.quotePath` on: as is, or in double
/// quotes with C escapes when it holds a control byte, a quote, a backslash,
/// DEL or any byte past ASCII.
fn quoted(out: &mut Vec<u8>, path: &[u8]) {
    let needs = path.iter().any(|&c| c < 0x20 || c == b'"' || c == b'\\' || c >= 0x7f);
    if !needs {
        out.extend_from_slice(path);
        return;
    }
    out.push(b'"');
    for &c in path {
        match c {
            0x07 => out.extend_from_slice(b"\\a"),
            0x08 => out.extend_from_slice(b"\\b"),
            b'\t' => out.extend_from_slice(b"\\t"),
            b'\n' => out.extend_from_slice(b"\\n"),
            0x0b => out.extend_from_slice(b"\\v"),
            0x0c => out.extend_from_slice(b"\\f"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            c if !(0x20..0x7f).contains(&c) => {
                out.push(b'\\');
                out.push(b'0' + (c >> 6));
                out.push(b'0' + ((c >> 3) & 7));
                out.push(b'0' + (c & 7));
            }
            c => out.push(c),
        }
    }
    out.push(b'"');
}
