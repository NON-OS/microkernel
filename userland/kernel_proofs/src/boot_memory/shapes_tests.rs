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
//! up to the end of its direct map, 256 GiB on x86_64, all in one span,
//! and never a byte the map does not call usable outside that span.

use super::bring_up::{bring_up, Steps};
use super::fallback::LOW;

const GIB: u64 = 1 << 30;
/// MAX_PHYSICAL_MEMORY and MAX_MANAGED_SPAN on x86_64, pinned in reach_tests.rs.
pub(super) const REACH: u64 = 256 * GIB;
pub(super) const MOST: u64 = 512 * GIB;

pub(super) fn managed_by(raw: &[(u64, u64)], reach: u64, most: u64) -> (u64, u64) {
    let steps = Steps { manage: &mut |_| true, reserve_boot: &mut || true, say: &mut |_| {} };
    bring_up(raw, reach, most, steps).expect("a map with usable memory brings up")
}

fn managed(raw: &[(u64, u64)]) -> (u64, u64) {
    managed_by(raw, REACH, MOST)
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
fn memory_past_64_gib_is_managed_up_to_the_direct_map() {
    for top in [65 * GIB, 128 * GIB, 192 * GIB, REACH] {
        let map = [(0x10_0000, 0x8000_0000), (4 * GIB, top)];
        assert_eq!(managed(&map), (LOW, top), "{} GiB", top / GIB);
    }
    for tib in [1u64, 2, 4, 8] {
        let top = tib << 40;
        let map = [(0x10_0000, 0x8000_0000), (4 * GIB, top / 2), (top / 2 + GIB, top)];
        assert_eq!(managed(&map), (LOW, REACH), "{tib} TiB stops at the direct map");
    }
}

#[test]
fn memory_only_past_the_direct_map_is_no_usable_memory() {
    let steps = Steps { manage: &mut |_| true, reserve_boot: &mut || true, say: &mut |_| {} };
    assert!(bring_up(&[(REACH, 2 * REACH)], REACH, MOST, steps).is_err());
}
