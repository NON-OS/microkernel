// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! One page changes and its neighbours keep what they had, at every size of
//! page the loader maps. The tables are frames in the memory of the test, so
//! the code that runs is the code the loader runs.

use crate::paging::constants::*;
use crate::paging::narrow::{narrow, Narrow};
use crate::paging::table::PageTable;
use crate::paging::walk::{walk, Reached};

#[repr(C, align(4096))]
struct Frame([u64; 512]);

fn frame() -> Result<u64, &'static str> {
    Ok(Box::leak(Box::new(Frame([0; 512]))) as *mut Frame as u64)
}

const BASE: u64 = DIRECTMAP_BASE;
const RW_NX: u64 = PTE_RW | PTE_NX;

/// A root with the first two GiB at `BASE` in pages of `1 << shift` bytes.
fn root(shift: u32, flags: u64) -> PageTable {
    let root = PageTable::from_phys(frame().unwrap());
    let pdpt = PageTable::from_phys(frame().unwrap());
    // SAFETY: frames of this test, used by nothing else.
    unsafe {
        root.write_entry(PML4_INDEX_DIRECTMAP, pdpt.phys | PTE_P | PTE_RW);
        for g in 0..2u64 {
            if shift == 30 {
                pdpt.write_entry(g as usize, (g << 30) | flags | PTE_PS | PTE_P);
                continue;
            }
            let pd = PageTable::from_phys(frame().unwrap());
            pdpt.write_entry(g as usize, pd.phys | PTE_P | PTE_RW);
            for i in 0..512u64 {
                pd.write_entry(i as usize, ((g << 30) + (i << 21)) | flags | PTE_PS | PTE_P);
            }
        }
    }
    root
}

fn at(root: PageTable, virt: u64) -> Option<Reached> {
    // SAFETY: the walk follows frames of this test.
    walk(&|t, i| unsafe { PageTable::from_phys(t).read_entry(i) }, root.phys, virt)
}

fn set(root: PageTable, virt: u64, len: u64, how: Narrow) -> Result<(), &'static str> {
    // SAFETY: the tables are frames of this test, and no CPU walks them.
    unsafe { narrow(root, virt, len, how, &mut frame) }
}

#[test]
fn the_pages_of_a_range_read_only_and_every_other_as_before() {
    for shift in [21, 30] {
        let r = root(shift, RW_NX);
        // Across a 2 MiB and a 1 GiB border.
        let (first, last) = ((1 << 30) - 0x3000, (1 << 30) + 0x1000);
        set(r, BASE + first, last + 1 - first, Narrow::ReadOnly).unwrap();
        for phys in (0..2u64 << 30).step_by(0x1000) {
            let got = at(r, BASE + phys).unwrap();
            let kept = !(first..=last).contains(&phys);
            assert_eq!(got, Reached { phys, writable: kept, runs: false }, "{phys:x}");
        }
    }
}

#[test]
fn the_loader_may_run_and_nothing_beside_it() {
    let r = root(30, RW_NX);
    set(r, BASE + 0x4000_1800, 0x1000, Narrow::Runs).unwrap();
    for (phys, runs) in
        [(0x4000_0000, false), (0x4000_1000, true), (0x4000_2000, true), (0x4000_3000, false)]
    {
        assert_eq!(at(r, BASE + phys), Some(Reached { phys, writable: true, runs }));
    }
}

#[test]
fn a_page_split_already_is_changed_in_place() {
    let r = root(30, RW_NX);
    set(r, BASE, 0x1000, Narrow::ReadOnly).unwrap();
    let mut none = || Err("no frame");
    // SAFETY: the tables are frames of this test, and no CPU walks them.
    unsafe { narrow(r, BASE + 0x5000, 0x1000, Narrow::ReadOnly, &mut none) }.unwrap();
    assert!(!at(r, BASE).unwrap().writable && !at(r, BASE + 0x5000).unwrap().writable);
    assert!(at(r, BASE + 0x1000).unwrap().writable);
}

#[test]
fn nothing_mapped_and_nothing_left_are_errors() {
    let r = root(30, RW_NX);
    assert!(set(r, BASE + (2 << 30), 1, Narrow::ReadOnly).is_err());
    assert!(set(r, u64::MAX, 2, Narrow::ReadOnly).is_err());
    // No bytes at an address with no mapping: nothing to do.
    assert!(set(r, BASE + (2 << 30) + 1, 0, Narrow::ReadOnly).is_ok());
    let mut none = || Err("no frame");
    // SAFETY: the tables are frames of this test, and no CPU walks them.
    let got = unsafe { narrow(r, BASE, 1, Narrow::ReadOnly, &mut none) };
    assert_eq!(got, Err("no frame"));
    assert!(at(r, BASE).unwrap().writable, "no half made split");
}

/// A page held read-only stops ring 0 only with CR0.WP on.
#[test]
fn the_jump_is_made_with_read_only_pages_enforced() {
    let switch = include_str!("../../src/paging/switch.rs");
    let at = |what: &str| switch.find(what).unwrap();
    assert!(at("load_cr3(pml4_phys) };") < at("    enforce_read_only();"));
}
