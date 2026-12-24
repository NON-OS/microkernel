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

//! A family under a box's memory ceiling, driven as the capsule drives it
//! (memory_wiring_tests.rs holds the shipped call sites to this): a mapping
//! takes what it adds before it is made, munmap gives back what it took away,
//! a fork takes a whole copy of its parent, and an exit gives back all it held.

use crate::boxed::memory::Ledger;
use crate::linux::guest::held::{backed_in, to_back};
use crate::linux::guest::region_cut::cut;
use crate::linux::guest::Region;

const MIB: u64 = 1 << 20;

fn backed(at: u64, len: u64) -> Region {
    Region { at, len, backed: true, access: true, ..Region::default() }
}

fn held(regions: &[Region]) -> u64 {
    backed_in(regions, 0, u64::MAX)
}

/// A family as the serve loop holds it: each guest's regions and what it
/// holds, against one ledger.
struct Family {
    guests: Vec<(Vec<Region>, u64)>,
    ledger: Ledger,
}

impl Family {
    fn new(room: u64) -> Self {
        Family { guests: vec![(Vec::new(), 0)], ledger: Ledger::new(Some(room), 0) }
    }

    /// Guest::map, Guest::commit and Guest::map_like.
    fn map(&mut self, g: usize, at: u64, len: u64) -> bool {
        let (regions, held) = &mut self.guests[g];
        let add = to_back(regions, at, len);
        if !self.ledger.take(add) {
            return false;
        }
        regions.push(backed(at, len));
        *held += add;
        true
    }

    /// Guest::unmap.
    fn unmap(&mut self, g: usize, at: u64, len: u64) {
        let (regions, held) = &mut self.guests[g];
        let freed = backed_in(regions, at, len);
        *regions = cut(regions, at, len);
        *held -= freed;
        self.ledger.give(freed);
    }

    /// fork_child: the copy is taken before the child is made.
    fn fork(&mut self, g: usize) -> Option<usize> {
        let (regions, held) = self.guests[g].clone();
        if !self.ledger.take(held) {
            return None;
        }
        self.guests.push((regions, held));
        Some(self.guests.len() - 1)
    }

    /// An exit, or exec's clear: everything the guest held goes back.
    fn end(&mut self, g: usize) {
        let held = core::mem::take(&mut self.guests[g].1);
        self.guests[g].0.clear();
        self.ledger.give(held);
    }

    fn check(&self) {
        let mut sum = 0;
        for (regions, held) in &self.guests {
            assert_eq!(*held, self::held(regions), "a guest holds what its regions back");
            sum += held;
        }
        assert_eq!(self.ledger.pages, sum, "the ledger holds what the family holds");
        assert!(self.ledger.pages <= self.ledger.room().unwrap(), "never past the line");
    }
}

#[test]
fn a_family_mapping_past_its_ceiling_is_refused() {
    let mut f = Family::new(64 * MIB);
    let mut at = 0x1000_0000;
    let mut made = 0;
    while f.map(0, at, MIB) {
        at += MIB;
        made += 1;
        f.check();
    }
    assert_eq!(made, 64, "every megabyte up to the line, none past it");
    // A mapping over what it already holds adds nothing, so it is taken.
    assert!(f.map(0, 0x1000_0000, 4 * MIB));
    f.check();
}

#[test]
fn a_fork_takes_its_copy_so_forking_does_not_pass_the_line() {
    let mut f = Family::new(64 * MIB);
    assert!(f.map(0, 0x1000_0000, 30 * MIB));
    let child = f.fork(0).expect("a copy of 30 MiB fits beside 30");
    f.check();
    assert!(f.fork(0).is_none(), "a third copy would pass 64 MiB");
    assert!(f.fork(child).is_none(), "and so would the child's own fork");
    assert!(!f.map(child, 0x5000_0000, 5 * MIB), "the child maps under the same line");
    f.check();
    f.end(child);
    assert_eq!(f.ledger.pages, 30 * MIB, "its exit gives its copy back");
    assert!(f.fork(0).is_some());
    f.check();
}

#[test]
fn mapping_and_unmapping_in_a_loop_never_fills_the_ceiling() {
    let mut f = Family::new(8 * MIB);
    for i in 0..10_000u64 {
        let at = 0x2000_0000 + (i % 7) * 0x10_0000;
        assert!(f.map(0, at, MIB), "round {i}");
        f.unmap(0, at, MIB);
    }
    f.check();
    assert_eq!(f.ledger.pages, 0);
    // A hole punched in the middle gives back only the hole.
    assert!(f.map(0, 0x3000_0000, 4 * MIB));
    f.unmap(0, 0x3000_0000 + MIB, MIB);
    assert_eq!(f.ledger.pages, 3 * MIB);
    f.unmap(0, 0x3000_0000, 4 * MIB);
    assert_eq!(f.ledger.pages, 0, "unmapping the hole again gives nothing twice");
    f.check();
}
