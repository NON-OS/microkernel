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

//! The hardware side of the boot DMA pass over a fake config space: keys,
//! requester ids, RMRR lengths, map regions and where each display
//! generation's BDSM is read, as the kernel's KernelHw reads them.

use std::collections::HashMap;

use super::hw_rule::{key, region, requester, rmrr, stolen};

fn space(words: &[(u16, u32)]) -> HashMap<u16, u32> {
    words.iter().copied().collect()
}

fn read(s: &HashMap<u16, u32>) -> impl Fn(u16) -> Option<u32> + '_ {
    move |o| s.get(&o).copied()
}

#[test]
fn a_function_is_keyed_by_device_and_function() {
    assert_eq!(key(0, 0, 0x1F, 2), (0, 0, 0xFA));
    assert_eq!(key(0x1000, 3, 1, 9), (0x1000, 3, 0x09), "the function's three bits");
    assert_eq!(key(0, 2, 0, 0), (0, 2, 0));
}

#[test]
fn a_requester_is_named_only_when_it_is_another_function() {
    let child = (0x1000, 0xE1, 0);
    assert_eq!(requester(child, (0, 0, 0x0E, 0)), Some((0, 0, 0x70)), "a VMD child's VMD");
    assert_eq!(requester((0, 2, 0), (0, 2, 0, 0)), None, "its own id");
}

#[test]
fn an_rmrr_and_a_map_entry_are_measured_in_bytes() {
    assert_eq!(rmrr((0x7B80_0000, 0x7F80_0000)), (0x7B80_0000, 0x400_0000));
    assert_eq!(region(0x1000, 3), (0x1000, 0x4000));
    assert_eq!(region(u64::MAX - 0x1000, 3), (u64::MAX - 0x1000, u64::MAX), "saturating");
}

#[test]
fn each_generation_reads_its_bdsm_where_it_keeps_it() {
    // GGC 0x0200: 64 MiB; BDSM 0x7B80_0001, the lock bit set.
    let low = space(&[(0x5C, 0x7B80_0001), (0xC0, 0x1111_0000), (0xC4, 0)]);
    let ggc = |_: u16| Some(0x0200u16);
    assert_eq!(stolen(0x5917, read(&low), ggc), Some((0x7B80_0000, 64 << 20)), "Kaby Lake: 0x5C");
    let wide = space(&[(0x5C, 0x2222_0000), (0xC0, 0x7B80_0000), (0xC4, 0x1)]);
    let got = stolen(0x9A49, read(&wide), ggc);
    assert_eq!(got, Some((0x1_7B80_0000, 64 << 20)), "Tiger Lake: 0xC0 and 0xC4");
    assert_eq!(stolen(0x56A0, read(&wide), ggc), None, "a discrete part");
    assert_eq!(stolen(0x5917, |_| None, ggc), None, "a register that does not read");
}

#[test]
fn kernel_hw_reads_through_these_rules() {
    let flat = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let hw = flat(include_str!("../../../../src/arch/x86_64/dma_pass/hw.rs"));
    for call in [
        "hw_rule::stolen(d.device_id,|o|c.read32(o).ok(),|o|c.read16(o).ok())",
        "ranges.into_iter().map(hw_rule::rmrr)",
        "hw_rule::region(e.physical_start,e.page_count)",
        "hw_rule::requester(ep.key(),(r.segment,r.bus,r.device,r.function))",
    ] {
        assert!(hw.contains(call), "{call}");
    }
    let walk = flat(include_str!("../../../../src/arch/x86_64/dma_pass/walk.rs"));
    assert!(walk.contains("devfn:super::hw_rule::key(a.segment,a.bus,a.device,a.function).2,"));
}
