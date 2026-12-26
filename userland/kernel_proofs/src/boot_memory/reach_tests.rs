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

//! What bounds the managed span, read where the kernel and the loader set it:
//! the kernel manages up to the end of the direct map the loader builds,
//! over a span whose bitmap fits a quarter of the bootstrap heap; a longer
//! run of RAM, as where RAM starts at 1 TiB, is cut at that budget from its
//! start, and the RAM left outside is counted for the boot line.

use super::bring_up::{bring_up, Steps};
use super::fallback::{left_out, within, LOW};
use super::shapes_tests::{managed_by, MOST, REACH};

const GIB: u64 = 1 << 30;
const BITMAP: &str = include_str!("../../../../src/memory/phys/constants/bitmap.rs");
const REGIONS: &str = include_str!("../../../../src/memory/layout/constants/regions.rs");
const LOADER: &str = include_str!("../../../../nonos-bootloader/src/paging/constants.rs");
const HEAP: &str = include_str!("../../../../src/memory/heap/constants.rs");
const SPAN: &str = include_str!("../../../../src/arch/x86_64/paging/direct_map_span.rs");

fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn the_reach_is_the_direct_map_the_loader_builds() {
    let size = "pubconstDIRECTMAP_SIZE:u64=0x0000_0040_0000_0000;";
    assert!(flat(LOADER).contains(size), "the loader maps 256 GiB");
    assert!(flat(REGIONS).contains(&format!("#[cfg(not(target_arch=\"aarch64\"))]{size}")));
    assert_eq!(0x0000_0040_0000_0000u64, REACH);
    let b = flat(BITMAP);
    assert!(b.contains("pubconstMAX_PHYSICAL_MEMORY:u64=DIRECTMAP_SIZE;"));
    assert!(b.contains("constMAX_BITMAP_SIZE:usize=BOOTSTRAP_HEAP_SIZE/4;"));
    assert!(b.contains("constMAX_MANAGED_SPAN:u64=MAX_FRAME_COUNTasu64*PAGE_SIZE_U64;"));
    // Held at build time in the x86_64 tree, whose direct map this is.
    assert!(flat(SPAN).contains("const_:()=assert!(MAX_PHYSICAL_MEMORY<=MAX_MANAGED_SPAN);"));
}

#[test]
fn the_bitmap_of_the_longest_span_fits_a_quarter_of_the_bootstrap_heap() {
    assert!(flat(HEAP).contains("pubconstBOOTSTRAP_HEAP_SIZE:usize=64*1024*1024;"));
    let heap: u64 = 64 << 20;
    assert_eq!(MOST / 4096 / 8, heap / 4, "16 MiB of bitmap for 512 GiB");
    const { assert!(REACH <= MOST, "the whole x86_64 direct map is one span") };
}

#[test]
fn a_run_longer_than_the_budget_is_cut_from_its_start() {
    let reach = 64 << 40;
    let map = [(1 << 40, (1 << 40) + 2048 * GIB)];
    assert_eq!(managed_by(&map, reach, MOST), (1 << 40, (1 << 40) + MOST));
    assert_eq!(within((LOW, 100), 1 << 40), (LOW, 100));
    assert_eq!(within((u64::MAX - 10, u64::MAX), 100), (u64::MAX - 10, u64::MAX));
}

#[test]
fn the_ram_left_outside_the_span_is_counted() {
    let map = [(0, 0x9F000), (LOW, 2 * GIB), (4 * GIB, 300 * GIB)];
    assert_eq!(left_out(&map, (LOW, REACH)), 44 * GIB, "only what lies past 256 GiB");
    assert_eq!(left_out(&map, (LOW, 300 * GIB)), 0, "below 1 MiB is never managed");
    assert_eq!(left_out(&map, (4 * GIB, 8 * GIB)), 2 * GIB - LOW + 292 * GIB);
    assert_eq!(left_out(&[], (LOW, REACH)), 0);
}

#[test]
fn the_largest_region_tried_after_a_refusal_is_cut_too() {
    let map = [(LOW, GIB), (1 << 40, (1 << 40) + 1024 * GIB)];
    let mut asked = Vec::new();
    let mut take = |r: (u64, u64)| {
        asked.push(r);
        asked.len() > 1
    };
    let steps = Steps { manage: &mut take, reserve_boot: &mut || true, say: &mut |_| {} };
    let got = bring_up(&map, 64 << 40, MOST, steps).expect("the largest region is managed");
    assert_eq!(got, (1 << 40, (1 << 40) + MOST));
}
