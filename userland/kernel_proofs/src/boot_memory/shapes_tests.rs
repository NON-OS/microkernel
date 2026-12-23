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

//! Bring-up of the frame allocator over the memory maps a machine may
//! hand over: from 512 MiB to several TiB, with the PCI hole below 4 GiB
//! and holes between banks. The kernel manages usable memory from 1 MiB
//! up to MAX_PHYSICAL_MEMORY and never a byte the map does not call usable
//! outside that span.

use super::bring_up::{bring_up, Steps};
use super::fallback::LOW;

const GIB: u64 = 1 << 30;
/// MAX_PHYSICAL_MEMORY (memory/phys/constants/bitmap.rs), pinned below.
const MAX: u64 = 64 * GIB;
const BITMAP: &str = include_str!("../../../../src/memory/phys/constants/bitmap.rs");

fn managed(raw: &[(u64, u64)]) -> (u64, u64) {
    let steps = Steps { manage: &mut |_| true, reserve_boot: &mut || true, say: &mut |_| {} };
    bring_up(raw, MAX, steps).expect("a map with usable memory brings up")
}

#[test]
fn the_limit_is_the_kernels() {
    let text: String = BITMAP.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(text.contains("pubconstMAX_PHYSICAL_MEMORY:u64=64*1024*1024*1024;"));
}

#[test]
fn a_small_machine_manages_all_of_its_memory_above_1_mib() {
    let half = [(0, 0x9F000), (0x10_0000, 512 << 20)];
    assert_eq!(managed(&half), (LOW, 512 << 20));
}

#[test]
fn the_pci_hole_and_bank_holes_stay_inside_one_span() {
    let map = [(0x10_0000, 0x8000_0000), (4 * GIB, 6 * GIB), (8 * GIB, 16 * GIB)];
    assert_eq!(managed(&map), (LOW, 16 * GIB), "the holes are marked in use inside it");
}

#[test]
fn several_tib_are_managed_up_to_the_limit_only() {
    for tib in [1u64, 2, 4, 8] {
        let top = tib << 40;
        let map = [(0x10_0000, 0x8000_0000), (4 * GIB, top / 2), (top / 2 + GIB, top)];
        let (lo, hi) = managed(&map);
        assert_eq!((lo, hi), (LOW, MAX), "{tib} TiB");
    }
}

#[test]
fn memory_only_above_the_limit_is_no_usable_memory() {
    let steps = Steps { manage: &mut |_| true, reserve_boot: &mut || true, say: &mut |_| {} };
    assert!(bring_up(&[(MAX, 2 * MAX)], MAX, steps).is_err());
}
