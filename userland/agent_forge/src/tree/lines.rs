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

//! A change as a reviewer reads it: a line diff of each file, with three
//! lines of context around each run of changes.

use super::diff::Change;

/// Past this many lines in either version a file is shown whole, not diffed:
/// the table below grows with the product of the two lengths.
const DIFF_MAX: usize = 3000;
const CONTEXT: usize = 3;

pub fn unified(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes {
        let text = |b: &Option<Vec<u8>>| {
            b.as_deref().map(String::from_utf8_lossy).unwrap_or_default().into_owned()
        };
        let (a, b) = (text(&c.before), text(&c.after));
        let old = if c.before.is_some() { format!("a/{}", c.path) } else { "/dev/null".into() };
        let new = if c.after.is_some() { format!("b/{}", c.path) } else { "/dev/null".into() };
        out.push_str(&format!("--- {old}\n+++ {new}\n"));
        out.push_str(&hunks(&a.lines().collect::<Vec<_>>(), &b.lines().collect::<Vec<_>>()));
    }
    out
}

/// How many lines a change adds and removes.
pub fn counts(c: &Change) -> (u32, u32) {
    let text = |b: &Option<Vec<u8>>| {
        b.as_deref().map(String::from_utf8_lossy).unwrap_or_default().into_owned()
    };
    let (a, b) = (text(&c.before), text(&c.after));
    let marks = marked(&a.lines().collect::<Vec<_>>(), &b.lines().collect::<Vec<_>>());
    let n = |m: char| marks.iter().filter(|(k, _)| *k == m).count() as u32;
    (n('+'), n('-'))
}

/// Each line of `a` and `b` marked kept (' '), removed ('-') or added ('+').
fn marked<'t>(a: &[&'t str], b: &[&'t str]) -> Vec<(char, &'t str)> {
    if a.len() > DIFF_MAX || b.len() > DIFF_MAX {
        return a.iter().map(|l| ('-', *l)).chain(b.iter().map(|l| ('+', *l))).collect();
    }
    let mut lcs = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] =
                if a[i] == b[j] { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            out.push((' ', a[i]));
            (i, j) = (i + 1, j + 1);
        } else if i < a.len() && (j == b.len() || lcs[i + 1][j] >= lcs[i][j + 1]) {
            out.push(('-', a[i]));
            i += 1;
        } else {
            out.push(('+', b[j]));
            j += 1;
        }
    }
    out
}

fn hunks(a: &[&str], b: &[&str]) -> String {
    let lines = marked(a, b);
    let near = |k: usize| {
        let lo = k.saturating_sub(CONTEXT);
        let hi = (k + CONTEXT + 1).min(lines.len());
        lines[lo..hi].iter().any(|(m, _)| *m != ' ')
    };
    let mut out = String::new();
    let mut shown = false;
    for (k, (mark, line)) in lines.iter().enumerate() {
        if near(k) {
            if !shown {
                out.push_str("@@\n");
            }
            out.push_str(&format!("{mark}{line}\n"));
        }
        shown = near(k);
    }
    out
}
