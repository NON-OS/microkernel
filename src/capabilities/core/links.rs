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

//! The derivation index: for every slot, its first child and its siblings,
//! so the capabilities derived from a slot are found by walking a list
//! instead of reading every slot of every table. It is the exact inverse of
//! `Cap.parent`, which stays the link the specification reads: an occupied
//! slot with parent p is on the list of p once, every slot on the list of p is
//! occupied with parent p, prev and next agree, and an empty slot is on no
//! list and heads none. `slot::put` and `slot::reparent` keep it; this file
//! is the only one that writes it.

use super::types::{SlotRef, Table};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Link {
    pub first: Option<SlotRef>,
    pub next: Option<SlotRef>,
    pub prev: Option<SlotRef>,
}

impl Link {
    pub const NONE: Link = Link { first: None, next: None, prev: None };
}

fn addressable(tables: &[Table], s: SlotRef) -> bool {
    let p = s.pid as usize;
    p < tables.len() && tables[p].live && (s.handle as usize) < tables[p].links.len()
}

/// The links of `s`, or none for a slot no table holds.
pub(super) fn at(tables: &[Table], s: SlotRef) -> Link {
    if addressable(tables, s) {
        tables[s.pid as usize].links[s.handle as usize]
    } else {
        Link::NONE
    }
}

/// Write the links of `s`, where a table holds it. Each change below reads
/// the links of a slot with `at`, changes fields and writes them back here, so
/// no closure reaches the extraction.
fn put_link(tables: &mut [Table], s: SlotRef, l: Link) {
    if addressable(tables, s) {
        tables[s.pid as usize].links[s.handle as usize] = l;
    }
}

pub(super) fn parent_of(tables: &[Table], s: SlotRef) -> Option<SlotRef> {
    if !addressable(tables, s) {
        return None;
    }
    tables[s.pid as usize].slots.get(s.handle as usize).copied().flatten()?.parent
}

/// `x`, which holds a capability, goes to the front of the list of its parent.
pub(super) fn link(tables: &mut [Table], x: SlotRef) {
    let Some(p) = parent_of(tables, x) else { return };
    if !addressable(tables, p) {
        return;
    }
    let head = at(tables, p).first;
    let mut lx = at(tables, x);
    lx.prev = None;
    lx.next = head;
    put_link(tables, x, lx);
    if let Some(h) = head {
        let mut lh = at(tables, h);
        lh.prev = Some(x);
        put_link(tables, h, lh);
    }
    let mut lp = at(tables, p);
    lp.first = Some(x);
    put_link(tables, p, lp);
}

/// `x` leaves the list of its parent; the list it heads is not touched.
pub(super) fn unlink(tables: &mut [Table], x: SlotRef) {
    let l = at(tables, x);
    if let Some(n) = l.next {
        let mut m = at(tables, n);
        m.prev = l.prev;
        put_link(tables, n, m);
    }
    match l.prev {
        Some(pr) => {
            let mut m = at(tables, pr);
            m.next = l.next;
            put_link(tables, pr, m);
        }
        None => {
            if let Some(p) = parent_of(tables, x) {
                if at(tables, p).first == Some(x) {
                    let mut m = at(tables, p);
                    m.first = l.next;
                    put_link(tables, p, m);
                }
            }
        }
    }
    let mut m = at(tables, x);
    m.next = None;
    m.prev = None;
    put_link(tables, x, m);
}

/// The index made again from the parent fields alone: for a state built
/// slot by slot, as a test builds one.
pub fn rebuild(tables: &mut [Table]) {
    let mut p = 0;
    while p < tables.len() {
        let mut h = 0;
        while h < tables[p].links.len() {
            tables[p].links[h] = Link::NONE;
            h += 1;
        }
        p += 1;
    }
    p = 0;
    while p < tables.len() {
        let mut h = 0;
        while h < tables[p].slots.len() {
            if tables[p].slots[h].is_some() {
                link(tables, SlotRef { pid: p as u32, handle: h as u32 });
            }
            h += 1;
        }
        p += 1;
    }
}
