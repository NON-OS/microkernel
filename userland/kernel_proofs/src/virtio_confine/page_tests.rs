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

//! The two registers of the probe in the one page it maps (NKA-2026-087): the
//! device names the offset of the common configuration, and at a page last
//! bytes the second register lay in the next page, which nothing mapped.

use super::virtio_rule::in_one_page;

const PROBE: &str = include_str!("../../../../src/hardware/broker/confine/virtio.rs");

#[test]
fn every_offset_in_two_pages_against_the_page_and_alignment() {
    for at in 0x1000u64..0x3000 {
        let off = at & 0xFFF;
        let want = at % 4 == 0 && off + 4 + 4 <= 0x1000;
        assert_eq!(in_one_page(at, 4), want, "{at:#x}");
    }
    assert!(!in_one_page(0x1FFC, 4), "the audit's offset");
    assert!(!in_one_page(0x1FF9, 4), "unaligned and crossing");
    assert!(in_one_page(0x1FF8, 4), "the last place both fit");
    assert!(!in_one_page(u64::MAX - 3, 4), "no overflow");
}

#[test]
fn the_probe_asks_before_it_maps_and_reads() {
    let ask = PROBE.find("if !in_one_page(at, FEATURE) {").expect("the rule asked");
    let map = PROBE.find("with_bar_page(page, |va| {").expect("the map");
    assert!(ask < map);
}
