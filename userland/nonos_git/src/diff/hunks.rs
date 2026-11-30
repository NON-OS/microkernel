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
//! The hunks of a unified diff, as git prints them.
//!
//! The grouping and the header follow xdiff's `xdl_emit_diff` and
//! `xdl_emit_hunk_hdr`: changes closer than twice the context join one hunk;
//! a range of length one is printed without its count, one of length zero
//! by the line before it; the header carries the nearest line above the hunk
//! that starts with a letter, `_` or `$` (`def_ff`), cut to 80 bytes.

extern crate alloc;

use alloc::vec::Vec;

/// One change: `chg1` lines removed at `i1`, `chg2` added at `i2`.
#[derive(Clone, Copy, Debug)]
struct Change {
    i1: usize,
    i2: usize,
    chg1: usize,
    chg2: usize,
}

/// git's context, three lines a side.
pub const CONTEXT: usize = 3;

/// The longest function line a hunk header carries (xemit.c `func_line`).
const FUNC_LEN: usize = 80;

/// Append the hunks for `old` against `new`, marked by `ra` and `rb`, to `out`.
pub fn hunks(old: &[&[u8]], new: &[&[u8]], ra: &[bool], rb: &[bool], out: &mut Vec<u8>) {
    let changes = script(ra, rb);
    let mut at = 0usize;
    while at < changes.len() {
        // The last change that joins this hunk.
        let mut last = at;
        while last + 1 < changes.len() {
            let prev = changes[last];
            let next = changes[last + 1];
            if next.i1 - (prev.i1 + prev.chg1) > 2 * CONTEXT {
                break;
            }
            last += 1;
        }
        emit(old, new, &changes[at..=last], out);
        at = last + 1;
    }
}

/// The changes, in order: each maximal run of marked lines on either side.
fn script(ra: &[bool], rb: &[bool]) -> Vec<Change> {
    let mut out = Vec::new();
    let (mut i1, mut i2) = (0usize, 0usize);
    while i1 < ra.len() || i2 < rb.len() {
        let c1 = i1 < ra.len() && ra[i1];
        let c2 = i2 < rb.len() && rb[i2];
        if c1 || c2 {
            let (s1, s2) = (i1, i2);
            while i1 < ra.len() && ra[i1] {
                i1 += 1;
            }
            while i2 < rb.len() && rb[i2] {
                i2 += 1;
            }
            out.push(Change { i1: s1, i2: s2, chg1: i1 - s1, chg2: i2 - s2 });
        } else {
            i1 += 1;
            i2 += 1;
        }
    }
    out
}

fn emit(old: &[&[u8]], new: &[&[u8]], hunk: &[Change], out: &mut Vec<u8>) {
    let first = hunk[0];
    let last = hunk[hunk.len() - 1];
    let s1 = first.i1.saturating_sub(CONTEXT);
    let s2 = first.i2.saturating_sub(CONTEXT);
    let lctx =
        CONTEXT.min(old.len() - (last.i1 + last.chg1)).min(new.len() - (last.i2 + last.chg2));
    let e1 = last.i1 + last.chg1 + lctx;
    let e2 = last.i2 + last.chg2 + lctx;

    let mut header = Vec::from(&b"@@ -"[..]);
    range(&mut header, s1 + 1, e1 - s1);
    header.extend_from_slice(b" +");
    range(&mut header, s2 + 1, e2 - s2);
    header.extend_from_slice(b" @@");
    if let Some(func) = func_line(old, s1) {
        if !func.is_empty() {
            header.push(b' ');
            // xdiff's header buffer is 128 bytes with room kept for '\n'.
            let room = 127usize.saturating_sub(header.len());
            header.extend_from_slice(&func[..func.len().min(room)]);
        }
    }
    header.push(b'\n');
    out.extend_from_slice(&header);

    let mut at1 = s1;
    for change in hunk {
        while at1 < change.i1 {
            line(out, b' ', old[at1]);
            at1 += 1;
        }
        for l in &old[change.i1..change.i1 + change.chg1] {
            line(out, b'-', l);
        }
        for l in &new[change.i2..change.i2 + change.chg2] {
            line(out, b'+', l);
        }
        at1 = change.i1 + change.chg1;
    }
    while at1 < e1 {
        line(out, b' ', old[at1]);
        at1 += 1;
    }
}

/// `start,count`, with the count left out when it is one, and a range of
/// none named by the line before it.
fn range(out: &mut Vec<u8>, start: usize, count: usize) {
    let shown = if count == 0 { start - 1 } else { start };
    push_num(out, shown);
    if count != 1 {
        out.push(b',');
        push_num(out, count);
    }
}

fn push_num(out: &mut Vec<u8>, n: usize) {
    let mut digits = [0u8; 20];
    let mut i = digits.len();
    let mut v = n;
    loop {
        i -= 1;
        digits[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    out.extend_from_slice(&digits[i..]);
}

fn line(out: &mut Vec<u8>, sign: u8, text: &[u8]) {
    out.push(sign);
    out.extend_from_slice(text);
    if !text.ends_with(b"\n") {
        out.extend_from_slice(b"\n\\ No newline at end of file\n");
    }
}

/// The nearest line above old line `s1` that git takes for a function name:
/// one starting with an ASCII letter, `_` or `$`, cut to 80 bytes and then
/// stripped of trailing whitespace.
fn func_line<'a>(old: &[&'a [u8]], s1: usize) -> Option<&'a [u8]> {
    for l in (0..s1).rev() {
        let rec = old[l];
        let Some(&c) = rec.first() else { continue };
        if c.is_ascii_alphabetic() || c == b'_' || c == b'$' {
            let mut len = rec.len().min(FUNC_LEN);
            while len > 0 && matches!(rec[len - 1], b' ' | b'\t' | b'\n' | b'\r') {
                len -= 1;
            }
            return Some(&rec[..len]);
        }
    }
    None
}
