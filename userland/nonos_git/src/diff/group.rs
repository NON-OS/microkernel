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

//! The runs of changed lines on one side, and the steps that move them.

/// The lines and change marks of one side, with a false mark before the first
/// line and after the last, as xdiff keeps them.
pub(super) struct Side<'a> {
    pub(super) recs: &'a [u32],
    pub(super) chg: &'a mut [bool],
}

impl Side<'_> {
    fn nrec(&self) -> usize {
        self.recs.len()
    }
    /// The mark of line `i`, where -1 and `nrec` read as unchanged.
    pub(super) fn changed(&self, i: isize) -> bool {
        i >= 0 && (i as usize) < self.nrec() && self.chg[i as usize]
    }
}

/// A run of changed lines `[start, end)`; empty where the side has none.
#[derive(Clone, Copy)]
pub(super) struct Group {
    pub(super) start: usize,
    pub(super) end: usize,
}

pub(super) fn group_init(s: &Side<'_>) -> Group {
    let mut end = 0;
    while s.changed(end as isize) {
        end += 1;
    }
    Group { start: 0, end }
}

pub(super) fn group_next(s: &Side<'_>, g: &mut Group) -> bool {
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

pub(super) fn group_previous(s: &Side<'_>, g: &mut Group) -> bool {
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

pub(super) fn slide_down(s: &mut Side<'_>, g: &mut Group) -> bool {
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

pub(super) fn slide_up(s: &mut Side<'_>, g: &mut Group) -> bool {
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
