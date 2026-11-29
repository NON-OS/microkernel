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
//! Sliding each run of changed lines to where git shows it.
//!
//! A shortest edit is often not unique: inserting a block after a repeated
//! line can be shown at either copy. git settles this after the diff, in
//! xdiff's `xdl_change_compact`: each run of changes is slid as far up, then
//! as far down, as it can go, and left aligned with a change on the other
//! side when there is one. Otherwise, with the indent heuristic git turns on
//! by default (`diff.indentHeuristic`), every place in between is scored by
//! the indentation and blank lines around its two edges, and the lowest
//! score wins. This is that pass, step for step, with xdiff's weights.

/// One side's lines and change marks, with a false mark before the first
/// line and after the last, as xdiff keeps them.
struct Side<'a> {
    recs: &'a [u32],
    chg: &'a mut [bool],
}

impl Side<'_> {
    fn nrec(&self) -> usize {
        self.recs.len()
    }
    /// The mark of line `i`, where -1 and `nrec` read as unchanged.
    fn changed(&self, i: isize) -> bool {
        i >= 0 && (i as usize) < self.nrec() && self.chg[i as usize]
    }
}

/// A run of changed lines `[start, end)`; empty where the side has none.
#[derive(Clone, Copy)]
struct Group {
    start: usize,
    end: usize,
}

fn group_init(s: &Side<'_>) -> Group {
    let mut end = 0;
    while s.changed(end as isize) {
        end += 1;
    }
    Group { start: 0, end }
}

fn group_next(s: &Side<'_>, g: &mut Group) -> bool {
    if g.end == s.nrec() {
        return false;
    }
    g.start = g.end + 1;
    g.end = g.start;
    while s.changed(g.end as isize) {
        g.end += 1;
    }
    true
}

fn group_previous(s: &Side<'_>, g: &mut Group) -> bool {
    if g.start == 0 {
        return false;
    }
    g.end = g.start - 1;
    g.start = g.end;
    while s.changed(g.start as isize - 1) {
        g.start -= 1;
    }
    true
}

fn slide_down(s: &mut Side<'_>, g: &mut Group) -> bool {
    if g.end < s.nrec() && s.recs[g.start] == s.recs[g.end] {
        s.chg[g.start] = false;
        s.chg[g.end] = true;
        g.start += 1;
        g.end += 1;
        while s.changed(g.end as isize) {
            g.end += 1;
        }
        true
    } else {
        false
    }
}

fn slide_up(s: &mut Side<'_>, g: &mut Group) -> bool {
    if g.start > 0 && s.recs[g.start - 1] == s.recs[g.end - 1] {
        g.start -= 1;
        g.end -= 1;
        s.chg[g.start] = true;
        s.chg[g.end] = false;
        while s.changed(g.start as isize - 1) {
            g.start -= 1;
        }
        true
    } else {
        false
    }
}

/// Compact the changes of `recs`/`chg` against the other side's. `lines` is
/// this side's text, which the indent heuristic reads; None turns it off.
pub fn compact(
    recs: &[u32],
    chg: &mut [bool],
    orecs: &[u32],
    ochg: &mut [bool],
    lines: Option<&[&[u8]]>,
) {
    let mut xdf = Side { recs, chg };
    let xdfo = Side { recs: orecs, chg: ochg };
    let mut g = group_init(&xdf);
    let mut go = group_init(&xdfo);
    loop {
        if g.end != g.start {
            let mut end_matching_other: Option<usize>;
            let mut earliest_end;
            loop {
                let groupsize = g.end - g.start;
                end_matching_other = None;
                while slide_up(&mut xdf, &mut g) {
                    // The other side's groups move in step; a missing one is
                    // a broken invariant, as in xdiff (BUG()).
                    let moved = group_previous(&xdfo, &mut go);
                    debug_assert!(moved, "group sync broken sliding up");
                }
                earliest_end = g.end;
                if go.end > go.start {
                    end_matching_other = Some(g.end);
                }
                loop {
                    if !slide_down(&mut xdf, &mut g) {
                        break;
                    }
                    let moved = group_next(&xdfo, &mut go);
                    debug_assert!(moved, "group sync broken sliding down");
                    if go.end > go.start {
                        end_matching_other = Some(g.end);
                    }
                }
                if groupsize == g.end - g.start {
                    break;
                }
            }
            let groupsize = g.end - g.start;
            if g.end == earliest_end {
                // No shifting was possible.
            } else if end_matching_other.is_some() {
                // Move back up to line the group up with the other side's.
                while go.end == go.start {
                    let up = slide_up(&mut xdf, &mut g);
                    debug_assert!(up, "match disappeared");
                    let moved = group_previous(&xdfo, &mut go);
                    debug_assert!(moved, "group sync broken sliding to match");
                }
            } else if let Some(lines) = lines {
                let mut shift = earliest_end as isize;
                let end = g.end as isize;
                let size = groupsize as isize;
                if end - size - 1 > shift {
                    shift = end - size - 1;
                }
                if end - INDENT_HEURISTIC_MAX_SLIDING > shift {
                    shift = end - INDENT_HEURISTIC_MAX_SLIDING;
                }
                let mut best: Option<(isize, Score)> = None;
                while shift <= end {
                    let mut score = Score { effective_indent: 0, penalty: 0 };
                    score_add_split(&measure_split(lines, shift), &mut score);
                    score_add_split(&measure_split(lines, shift - size), &mut score);
                    if best.as_ref().is_none_or(|(_, b)| score_cmp(&score, b) <= 0) {
                        best = Some((shift, score));
                    }
                    shift += 1;
                }
                if let Some((best_shift, _)) = best {
                    while g.end as isize > best_shift {
                        let up = slide_up(&mut xdf, &mut g);
                        debug_assert!(up, "best shift unreached");
                        let moved = group_previous(&xdfo, &mut go);
                        debug_assert!(moved, "group sync broken sliding to blank line");
                    }
                }
            }
        }
        if !group_next(&xdf, &mut g) {
            break;
        }
        let moved = group_next(&xdfo, &mut go);
        debug_assert!(moved, "group sync broken moving to next group");
    }
}

/// xdiff's indent heuristic weights (xdiffi.c).
const MAX_INDENT: i32 = 200;
const MAX_BLANKS: i32 = 20;
const START_OF_FILE_PENALTY: i32 = 1;
const END_OF_FILE_PENALTY: i32 = 21;
const TOTAL_BLANK_WEIGHT: i32 = -30;
const POST_BLANK_WEIGHT: i32 = 6;
const RELATIVE_INDENT_PENALTY: i32 = -4;
const RELATIVE_INDENT_WITH_BLANK_PENALTY: i32 = 10;
const RELATIVE_OUTDENT_PENALTY: i32 = 24;
const RELATIVE_OUTDENT_WITH_BLANK_PENALTY: i32 = 17;
const RELATIVE_DEDENT_PENALTY: i32 = 23;
const RELATIVE_DEDENT_WITH_BLANK_PENALTY: i32 = 17;
const INDENT_WEIGHT: i32 = 60;
const INDENT_HEURISTIC_MAX_SLIDING: isize = 100;

/// A line's indent, tabs to the next multiple of eight, other whitespace
/// counting for nothing; -1 for a line of only whitespace.
fn get_indent(rec: &[u8]) -> i32 {
    let mut ret = 0i32;
    for &c in rec {
        if !matches!(c, b' ' | b'\t' | b'\n' | b'\r') {
            return ret;
        } else if c == b' ' {
            ret += 1;
        } else if c == b'\t' {
            ret += 8 - ret % 8;
        }
        if ret >= MAX_INDENT {
            return MAX_INDENT;
        }
    }
    -1
}

struct Measurement {
    end_of_file: bool,
    indent: i32,
    pre_blank: i32,
    pre_indent: i32,
    post_blank: i32,
    post_indent: i32,
}

/// What surrounds a split just before line `split`.
fn measure_split(lines: &[&[u8]], split: isize) -> Measurement {
    let nrec = lines.len() as isize;
    let (end_of_file, indent) =
        if split >= nrec { (true, -1) } else { (false, get_indent(lines[split as usize])) };
    let mut m = Measurement {
        end_of_file,
        indent,
        pre_blank: 0,
        pre_indent: -1,
        post_blank: 0,
        post_indent: -1,
    };
    let mut i = split - 1;
    while i >= 0 {
        m.pre_indent = get_indent(lines[i as usize]);
        if m.pre_indent != -1 {
            break;
        }
        m.pre_blank += 1;
        if m.pre_blank == MAX_BLANKS {
            m.pre_indent = 0;
            break;
        }
        i -= 1;
    }
    i = split + 1;
    while i < nrec {
        m.post_indent = get_indent(lines[i as usize]);
        if m.post_indent != -1 {
            break;
        }
        m.post_blank += 1;
        if m.post_blank == MAX_BLANKS {
            m.post_indent = 0;
            break;
        }
        i += 1;
    }
    m
}

struct Score {
    effective_indent: i32,
    penalty: i32,
}

fn score_add_split(m: &Measurement, s: &mut Score) {
    if m.pre_indent == -1 && m.pre_blank == 0 {
        s.penalty += START_OF_FILE_PENALTY;
    }
    if m.end_of_file {
        s.penalty += END_OF_FILE_PENALTY;
    }
    let post_blank = if m.indent == -1 { 1 + m.post_blank } else { 0 };
    let total_blank = m.pre_blank + post_blank;
    s.penalty += TOTAL_BLANK_WEIGHT * total_blank;
    s.penalty += POST_BLANK_WEIGHT * post_blank;
    let indent = if m.indent != -1 { m.indent } else { m.post_indent };
    let any_blanks = total_blank != 0;
    s.effective_indent += indent;
    if indent == -1 || m.pre_indent == -1 {
        // No adjustment.
    } else if indent > m.pre_indent {
        s.penalty +=
            if any_blanks { RELATIVE_INDENT_WITH_BLANK_PENALTY } else { RELATIVE_INDENT_PENALTY };
    } else if indent == m.pre_indent {
        // No adjustment.
    } else if m.post_indent != -1 && m.post_indent > indent {
        s.penalty +=
            if any_blanks { RELATIVE_OUTDENT_WITH_BLANK_PENALTY } else { RELATIVE_OUTDENT_PENALTY };
    } else {
        s.penalty +=
            if any_blanks { RELATIVE_DEDENT_WITH_BLANK_PENALTY } else { RELATIVE_DEDENT_PENALTY };
    }
}

/// Negative when `a` is the better split, as xdiff's `score_cmp`.
fn score_cmp(a: &Score, b: &Score) -> i32 {
    let cmp_indents = i32::from(a.effective_indent > b.effective_indent)
        - i32::from(a.effective_indent < b.effective_indent);
    INDENT_WEIGHT * cmp_indents + (a.penalty - b.penalty)
}
