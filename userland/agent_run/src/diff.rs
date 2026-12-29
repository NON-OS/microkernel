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

//! The lines a new version of a file changed from the last, as a person
//! reads a diff: `-` for a line gone, `+` for a line come, the lines
//! around each change kept as they were, with a space.

use alloc::string::String;
use alloc::vec::Vec;

/// Files longer than this in lines are said as replaced whole, so the
/// table below stays small on a small machine.
const LINES_MAX: usize = 2000;
const AROUND: usize = 2;

/// The diff of `old` to `new`; empty when they are the same text.
pub fn lines(old: &str, new: &str) -> String {
    if old == new {
        return String::new();
    }
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let mut out = String::new();
    if a.len() > LINES_MAX || b.len() > LINES_MAX {
        a.iter().for_each(|l| push(&mut out, '-', l));
        b.iter().for_each(|l| push(&mut out, '+', l));
        return out;
    }
    // The longest common subsequence, from the end, then walked forward.
    let (n, m) = (a.len(), b.len());
    let mut len = alloc::vec![0u16; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            len[at(i, j)] = if a[i] == b[j] {
                len[at(i + 1, j + 1)] + 1
            } else {
                len[at(i + 1, j)].max(len[at(i, j + 1)])
            };
        }
    }
    let mut ops: Vec<(char, &str)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            ops.push((' ', a[i]));
            i += 1;
            j += 1;
        } else if j < m && (i == n || len[at(i, j + 1)] > len[at(i + 1, j)]) {
            ops.push(('+', b[j]));
            j += 1;
        } else {
            ops.push(('-', a[i]));
            i += 1;
        }
    }
    let changed: Vec<bool> = ops.iter().map(|(c, _)| *c != ' ').collect();
    let mut gap = false;
    for (k, (c, l)) in ops.iter().enumerate() {
        let lo = k.saturating_sub(AROUND);
        let hi = (k + AROUND + 1).min(ops.len());
        if changed[lo..hi].iter().any(|x| *x) {
            if gap {
                out.push_str("...\n");
                gap = false;
            }
            push(&mut out, *c, l);
        } else if !out.is_empty() {
            gap = true;
        }
    }
    out
}

fn push(out: &mut String, c: char, l: &str) {
    out.push(c);
    out.push_str(l);
    out.push('\n');
}
