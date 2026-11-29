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
//! Merging one file's three versions, as git's xdiff does (`xmerge.c`).
//!
//! Each side is diffed against the base (with the histogram diff, which is
//! what git's merge uses), the two edit scripts are walked together, and
//! changes that touch the same base lines become conflicts. At git's merge
//! level (`XDL_MERGE_ZEALOUS`) a conflict is then refined by diffing the two
//! sides' versions of it, so only the lines that truly differ are shown as
//! conflicting, and conflicts with three or fewer lines between them are
//! joined. Markers are seven characters, labelled with the two names.

extern crate alloc;

use alloc::vec::Vec;

use crate::diff::{marks, split_lines};

/// How eagerly overlapping changes are resolved (xdiff's `level`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    /// Every overlap is a conflict.
    Minimal,
    /// Overlaps are conflicts unless both sides made the same change.
    Eager,
    /// Conflicts are narrowed to the lines that differ (`git merge`).
    Zealous,
    /// As zealous, and lines without a letter or digit between two
    /// conflicts are folded in too (`git merge-file`).
    ZealousAlnum,
}

/// What a merge made, and how many conflicts it left.
pub struct Merged {
    pub content: Vec<u8>,
    pub conflicts: usize,
}

/// One change in a side's edit script: `chg1` base lines at `i1` became
/// `chg2` lines at `i2` of that side.
#[derive(Clone, Copy, Debug)]
struct Change {
    i1: usize,
    i2: usize,
    chg1: usize,
    chg2: usize,
}

/// One region of the result. mode 0 is a conflict; 1 takes side one, 2
/// side two, 3 both; 4 marks a conflict that refinement showed to be two
/// identical changes. `i1`/`i2` point into each side's lines, `i0` into the
/// base's.
#[derive(Clone, Copy, Debug)]
struct Region {
    mode: u8,
    i0: isize,
    chg0: isize,
    i1: isize,
    chg1: isize,
    i2: isize,
    chg2: isize,
}

const MARKER: usize = 7;

/// Merge `ours` and `theirs`, both descended from `base`. `name1` and
/// `name2` label the conflict markers.
pub fn merge_file(
    base: &[u8],
    ours: &[u8],
    theirs: &[u8],
    name1: &[u8],
    name2: &[u8],
    level: Level,
) -> Option<Merged> {
    let b = split_lines(base);
    let o = split_lines(ours);
    let t = split_lines(theirs);
    let s1 = script(&b, &o)?;
    let s2 = script(&b, &t)?;
    if s1.is_empty() {
        return Some(Merged { content: theirs.to_vec(), conflicts: 0 });
    }
    if s2.is_empty() {
        return Some(Merged { content: ours.to_vec(), conflicts: 0 });
    }
    do_merge(&b, &o, &t, &s1, &s2, name1, name2, level)
}

/// The edit script from `from` to `to`, as the histogram diff with git's
/// compaction (and no indent heuristic, which a merge does not use) gives it.
fn script(from: &[&[u8]], to: &[&[u8]]) -> Option<Vec<Change>> {
    let (ra, rb) = marks(from, to, false, true)?;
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
    Some(out)
}

/// `xdl_append_merge`: a region that overlaps the last one is folded in.
fn append(regions: &mut Vec<Region>, r: Region) {
    if let Some(m) = regions.last_mut() {
        if r.i1 <= m.i1 + m.chg1 || r.i2 <= m.i2 + m.chg2 {
            if r.mode != m.mode {
                m.mode = 0;
            }
            m.chg0 = r.i0 + r.chg0 - m.i0;
            m.chg1 = r.i1 + r.chg1 - m.i1;
            m.chg2 = r.i2 + r.chg2 - m.i2;
            return;
        }
    }
    regions.push(r);
}

#[allow(clippy::too_many_arguments)]
fn do_merge(
    base: &[&[u8]],
    ours: &[&[u8]],
    theirs: &[&[u8]],
    s1: &[Change],
    s2: &[Change],
    name1: &[u8],
    name2: &[u8],
    level: Level,
) -> Option<Merged> {
    let mut regions: Vec<Region> = Vec::new();
    let (mut a, mut b) = (0usize, 0usize);
    let n0 = base.len() as isize;
    while a < s1.len() && b < s2.len() {
        let x1 = s1[a];
        let x2 = s2[b];
        let (x1i1, x1i2, x1c1, x1c2) =
            (x1.i1 as isize, x1.i2 as isize, x1.chg1 as isize, x1.chg2 as isize);
        let (x2i1, x2i2, x2c1, x2c2) =
            (x2.i1 as isize, x2.i2 as isize, x2.chg1 as isize, x2.chg2 as isize);
        if x1i1 + x1c1 < x2i1 {
            append(
                &mut regions,
                Region {
                    mode: 1,
                    i0: x1i1,
                    chg0: x1c1,
                    i1: x1i2,
                    chg1: x1c2,
                    i2: x2i2 - x2i1 + x1i1,
                    chg2: x1c1,
                },
            );
            a += 1;
            continue;
        }
        if x2i1 + x2c1 < x1i1 {
            append(
                &mut regions,
                Region {
                    mode: 2,
                    i0: x2i1,
                    chg0: x2c1,
                    i1: x1i2 - x1i1 + x2i1,
                    chg1: x2c1,
                    i2: x2i2,
                    chg2: x2c2,
                },
            );
            b += 1;
            continue;
        }
        let same = level != Level::Minimal
            && x1i1 == x2i1
            && x1c1 == x2c1
            && x1c2 == x2c2
            && ours[x1.i2..x1.i2 + x1.chg2] == theirs[x2.i2..x2.i2 + x2.chg2];
        if !same {
            let off = x1i1 - x2i1;
            let ffo = off + x1c1 - x2c1;
            let (mut i0, mut i1, mut i2) = (x1i1, x1i2, x2i2);
            if off > 0 {
                i0 -= off;
                i1 -= off;
            } else {
                i2 += off;
            }
            let mut chg0 = x1i1 + x1c1 - i0;
            let mut chg1 = x1i2 + x1c2 - i1;
            let mut chg2 = x2i2 + x2c2 - i2;
            if ffo < 0 {
                chg0 -= ffo;
                chg1 -= ffo;
            } else {
                chg2 += ffo;
            }
            append(&mut regions, Region { mode: 0, i0, chg0, i1, chg1, i2, chg2 });
        }
        let e1 = x1i1 + x1c1;
        let e2 = x2i1 + x2c1;
        if e1 >= e2 {
            b += 1;
        }
        if e2 >= e1 {
            a += 1;
        }
    }
    let (n1, n2) = (ours.len() as isize, theirs.len() as isize);
    while a < s1.len() {
        let x1 = s1[a];
        append(
            &mut regions,
            Region {
                mode: 1,
                i0: x1.i1 as isize,
                chg0: x1.chg1 as isize,
                i1: x1.i2 as isize,
                chg1: x1.chg2 as isize,
                i2: x1.i1 as isize + n2 - n0,
                chg2: x1.chg1 as isize,
            },
        );
        a += 1;
    }
    while b < s2.len() {
        let x2 = s2[b];
        append(
            &mut regions,
            Region {
                mode: 2,
                i0: x2.i1 as isize,
                chg0: x2.chg1 as isize,
                i1: x2.i1 as isize + n1 - n0,
                chg1: x2.chg1 as isize,
                i2: x2.i2 as isize,
                chg2: x2.chg2 as isize,
            },
        );
        b += 1;
    }
    if level >= Level::Zealous {
        regions = refine_conflicts(ours, theirs, regions)?;
        simplify_non_conflicts(ours, &mut regions, level > Level::Zealous);
    }
    let conflicts = regions.iter().filter(|r| r.mode == 0).count();
    let content = fill(base, ours, theirs, &regions, name1, name2);
    Some(Merged { content, conflicts })
}

/// `xdl_refine_conflicts`: diff the two sides' versions of each conflict and
/// keep as conflicts only the parts that differ.
fn refine_conflicts(ours: &[&[u8]], theirs: &[&[u8]], regions: Vec<Region>) -> Option<Vec<Region>> {
    let mut out = Vec::with_capacity(regions.len());
    for m in regions {
        if m.mode != 0 || m.chg1 == 0 || m.chg2 == 0 {
            out.push(m);
            continue;
        }
        let one = &ours[m.i1 as usize..(m.i1 + m.chg1) as usize];
        let two = &theirs[m.i2 as usize..(m.i2 + m.chg2) as usize];
        let changes = script(one, two)?;
        if changes.is_empty() {
            out.push(Region { mode: 4, ..m });
            continue;
        }
        for c in changes {
            out.push(Region {
                mode: 0,
                i0: m.i0,
                chg0: m.chg0,
                i1: c.i1 as isize + m.i1,
                chg1: c.chg1 as isize,
                i2: c.i2 as isize + m.i2,
                chg2: c.chg2 as isize,
            });
        }
    }
    Some(out)
}

/// `xdl_simplify_non_conflicts`: two conflicts with three or fewer lines
/// between them become one, since that takes no more room.
fn simplify_non_conflicts(ours: &[&[u8]], regions: &mut Vec<Region>, if_no_alnum: bool) {
    let mut at = 0usize;
    while at + 1 < regions.len() {
        let m = regions[at];
        let next = regions[at + 1];
        let begin = m.i1 + m.chg1;
        let end = next.i1;
        let keep_apart = m.mode != 0
            || next.mode != 0
            || (end - begin > 3
                && (!if_no_alnum
                    || ours[begin as usize..end as usize]
                        .iter()
                        .any(|l| l.iter().any(|c| c.is_ascii_alphanumeric()))));
        if keep_apart {
            at += 1;
        } else {
            regions[at].chg1 = next.i1 + next.chg1 - m.i1;
            regions[at].chg2 = next.i2 + next.chg2 - m.i2;
            regions.remove(at + 1);
        }
    }
}

/// `is_eol_crlf`: 1 when line `i` ends in CR LF, 0 for LF, -1 unknown.
fn eol_crlf(lines: &[&[u8]], i: usize) -> i8 {
    let n = lines.len();
    if n == 0 {
        return -1;
    }
    let ends_crlf = |l: &[u8]| l.len() > 1 && l[l.len() - 2] == b'\r';
    if i + 1 < n {
        return i8::from(ends_crlf(lines[i]));
    }
    let last = lines[i];
    if last.last() == Some(&b'\n') {
        return i8::from(ends_crlf(last));
    }
    if i == 0 {
        return -1;
    }
    i8::from(ends_crlf(lines[i - 1]))
}

/// `is_cr_needed`: whether the markers and added newlines of a region take
/// CR LF, following the lines around it.
fn cr_needed(base: &[&[u8]], ours: &[&[u8]], theirs: &[&[u8]], m: &Region) -> bool {
    let at = |i: isize| if i > 0 { (i - 1) as usize } else { 0 };
    let mut needs = eol_crlf(ours, at(m.i1));
    if needs != 0 {
        needs = eol_crlf(theirs, at(m.i2));
    }
    if needs != 0 {
        needs = eol_crlf(base, 0);
    }
    needs > 0
}

/// `xdl_recs_copy`: lines `[i, i + count)`, with a newline added to the
/// last when `add_nl` and it has none.
fn copy(out: &mut Vec<u8>, lines: &[&[u8]], i: isize, count: isize, needs_cr: bool, add_nl: bool) {
    if count < 1 {
        return;
    }
    for l in &lines[i as usize..(i + count) as usize] {
        out.extend_from_slice(l);
    }
    if add_nl {
        let last = lines[(i + count - 1) as usize];
        if last.last() != Some(&b'\n') {
            if needs_cr {
                out.push(b'\r');
            }
            out.push(b'\n');
        }
    }
}

fn marker(out: &mut Vec<u8>, c: u8, name: &[u8], needs_cr: bool) {
    out.extend(core::iter::repeat_n(c, MARKER));
    if !name.is_empty() {
        out.push(b' ');
        out.extend_from_slice(name);
    }
    if needs_cr {
        out.push(b'\r');
    }
    out.push(b'\n');
}

/// `xdl_fill_merge_buffer`, for git's default conflict style.
fn fill(
    base: &[&[u8]],
    ours: &[&[u8]],
    theirs: &[&[u8]],
    regions: &[Region],
    name1: &[u8],
    name2: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i: isize = 0;
    for m in regions {
        match m.mode {
            0 => {
                let needs_cr = cr_needed(base, ours, theirs, m);
                copy(&mut out, ours, i, m.i1 - i, false, false);
                marker(&mut out, b'<', name1, needs_cr);
                copy(&mut out, ours, m.i1, m.chg1, needs_cr, true);
                marker(&mut out, b'=', b"", needs_cr);
                copy(&mut out, theirs, m.i2, m.chg2, needs_cr, true);
                marker(&mut out, b'>', name2, needs_cr);
            }
            mode if mode & 3 != 0 => {
                copy(&mut out, ours, i, m.i1 - i, false, false);
                if mode & 1 != 0 {
                    let needs_cr = cr_needed(base, ours, theirs, m);
                    copy(&mut out, ours, m.i1, m.chg1, needs_cr, mode & 2 != 0);
                }
                if mode & 2 != 0 {
                    copy(&mut out, theirs, m.i2, m.chg2, false, false);
                }
            }
            _ => continue,
        }
        i = m.i1 + m.chg1;
    }
    copy(&mut out, ours, i, ours.len() as isize - i, false, false);
    out
}
