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

//! Two threads of one capsule backing the same fixed range, each having
//! found it empty (NKA-2026-069), over one page table modelled as a map from
//! page to frame. With the leaf replaced, the frames of the second thread stand
//! where the first did, and the first are held by no table and freed by
//! no teardown. With a present leaf refused, as the MkMmap of the kernel now
//! installs, the second thread maps nothing and frees what it took.

use std::collections::{BTreeMap, BTreeSet};

use super::map_loop::{map_loop, MapOps};

const KERNEL_MAP: &str =
    include_str!("../../../../src/syscall/microkernel/memory/va/map_kernel.rs");
const INSTALL: &str = include_str!("../../../../src/memory/paging/manager/mapping/install.rs");

#[derive(Default)]
struct Machine {
    table: BTreeMap<u64, u32>,
    held: BTreeSet<u32>,
    next: u32,
}

struct Thread<'a> {
    m: &'a mut Machine,
    base: u64,
    fresh: bool,
}

impl MapOps for Thread<'_> {
    type Frame = u32;
    fn serve_shootdowns(&mut self) {}
    fn window(&mut self) {}
    fn allocate(&mut self) -> Option<u32> {
        self.m.next += 1;
        self.m.held.insert(self.m.next);
        Some(self.m.next)
    }
    fn zero(&mut self, _: u32) -> bool {
        true
    }
    fn map(&mut self, i: usize, f: u32) -> bool {
        let page = self.base + i as u64;
        if self.fresh && self.m.table.contains_key(&page) {
            return false;
        }
        self.m.table.insert(page, f);
        true
    }
    fn free(&mut self, f: u32) {
        self.m.held.remove(&f);
    }
    fn rollback(&mut self, mapped: usize) {
        for i in 0..mapped {
            if let Some(f) = self.m.table.remove(&(self.base + i as u64)) {
                self.m.held.remove(&f);
            }
        }
    }
}

/// Frames allocated, never freed, and in no table: lost for good.
fn orphaned(m: &Machine) -> usize {
    let mapped: BTreeSet<u32> = m.table.values().copied().collect();
    m.held.difference(&mapped).count()
}

fn race(fresh: bool, first: (u64, usize), second: (u64, usize)) -> (Machine, bool, bool) {
    let mut m = Machine::default();
    let a = map_loop(&mut Thread { m: &mut m, base: first.0, fresh }, first.1);
    let b = map_loop(&mut Thread { m: &mut m, base: second.0, fresh }, second.1);
    (m, a, b)
}

#[test]
fn a_replaced_leaf_orphaned_the_first_threads_frames() {
    let (m, a, b) = race(false, (0, 8), (0, 8));
    assert!(a && b);
    assert_eq!(orphaned(&m), 8);
}

#[test]
fn every_overlap_of_two_ranges_leaves_no_frame_orphaned() {
    for first in 0..6u64 {
        for len_a in 1..6usize {
            for second in 0..6u64 {
                for len_b in 1..6usize {
                    let (m, a, b) = race(true, (first, len_a), (second, len_b));
                    assert!(a);
                    let overlap = second < first + len_a as u64 && first < second + len_b as u64;
                    assert_eq!(b, !overlap, "a {first}+{len_a} b {second}+{len_b}");
                    assert_eq!(orphaned(&m), 0, "a {first}+{len_a} b {second}+{len_b}");
                }
            }
        }
    }
}

#[test]
fn the_kernels_mmap_installs_fresh_leaves_only() {
    assert!(KERNEL_MAP.contains("map_page_fresh(va, frame, self.perms)"));
    assert!(!KERNEL_MAP.contains("map_page(va, frame"));
    let refuse = INSTALL.find("if fresh && pte_is_present(old) {").expect("the refusal");
    let write = INSTALL.find("store(&mut l1[l1_idx], descriptor::leaf(").expect("the write");
    assert!(refuse < write, "the leaf is written before the refusal");
}
