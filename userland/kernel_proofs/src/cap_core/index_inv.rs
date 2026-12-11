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
//! The derivation index invariant (core/links.rs), as it is stated for
//! the refinement: it is exactly the inverse of the parent of every capability,
//! its lists well formed, and an empty slot on no list and heading none.

use std::collections::BTreeSet;

use super::core_rule::links::Link;
use super::core_rule::{SlotRef, Table};

fn link(t: &[Table], s: SlotRef) -> Link {
    t[s.pid as usize].links[s.handle as usize]
}

pub fn check(t: &[Table], out: &mut Vec<String>) {
    let mut listed = BTreeSet::new();
    for (p, table) in t.iter().enumerate() {
        if table.links.len() != table.slots.len() {
            out.push(format!("table {p}: {} links for {} slots", table.links.len(), table.slots.len()));
            continue;
        }
        for h in 0..table.slots.len() {
            let owner = SlotRef { pid: p as u32, handle: h as u32 };
            let (mut at, mut prev, mut steps) = (table.links[h].first, None, 0);
            if table.slots[h].is_none() && table.links[h] != Link::NONE {
                out.push(format!("empty slot {owner:?} has links {:?}", table.links[h]));
            }
            while let Some(c) = at {
                steps += 1;
                if steps > 1 << 20 || !listed.insert((c.pid, c.handle)) {
                    out.push(format!("{c:?} on a list twice, or a list without end, under {owner:?}"));
                    break;
                }
                let parent = t[c.pid as usize].slots[c.handle as usize].and_then(|k| k.parent);
                if parent != Some(owner) {
                    out.push(format!("{c:?} on {owner:?}'s list, its parent is {parent:?}"));
                }
                if link(t, c).prev != prev {
                    out.push(format!("{c:?}: prev {:?}, the list says {prev:?}", link(t, c).prev));
                }
                prev = Some(c);
                at = link(t, c).next;
            }
        }
    }
    for (p, table) in t.iter().enumerate() {
        for (h, k) in table.slots.iter().enumerate() {
            let x = SlotRef { pid: p as u32, handle: h as u32 };
            if k.is_some_and(|k| k.parent.is_some()) && !listed.contains(&(x.pid, x.handle)) {
                out.push(format!("{x:?} has a parent and is on no list"));
            }
        }
    }
}
