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

//! The memory a CRB part answers on (src/security/tpm/crb/reach_rule.rs),
//! which the MMIO broker and the ACPI region rule keep from capsules beside
//! the register window: AMD's firmware TPM puts its control area and buffers
//! in reserved memory, where the ACPI rule otherwise grants OperationRegions.

use super::reach_rule::reach;
use std::collections::BTreeMap;

const CMD_SIZE: u32 = 0x18;
const CMD_LOW: u32 = 0x1C;
const CMD_HIGH: u32 = 0x20;
const RSP_SIZE: u32 = 0x24;
const RSP_LOW: u32 = 0x28;
const RSP_HIGH: u32 = 0x2C;

fn regs(pairs: &[(u32, u32)]) -> impl Fn(u32) -> Option<u32> {
    let m: BTreeMap<u32, u32> = pairs.iter().copied().collect();
    move |r| m.get(&r).copied()
}

#[test]
fn an_amd_shaped_part_has_its_control_area_and_both_buffers_kept() {
    let r = regs(&[
        (CMD_SIZE, 0xF80),
        (CMD_LOW, 0xBFF7_1000),
        (CMD_HIGH, 0),
        (RSP_SIZE, 0xF80),
        (RSP_LOW, 0xBFF7_2000),
        (RSP_HIGH, 0),
    ]);
    let got = reach(0xBFF7_0000, r);
    assert_eq!(got, [(0xBFF7_0000, 0xBFF7_1000), (0xBFF7_1000, 0xBFF7_2000), (0xBFF7_2000, 0xBFF7_3000)]);
}

#[test]
fn a_span_is_whole_pages_even_when_it_starts_inside_one() {
    let r = regs(&[(CMD_SIZE, 0x80), (CMD_LOW, 0xFED4_0080), (CMD_HIGH, 0), (RSP_SIZE, 0x1001), (RSP_LOW, 0x8000_0F00), (RSP_HIGH, 1)]);
    let got = reach(0xFED4_0040, r);
    assert_eq!(got[0], (0xFED4_0000, 0xFED4_1000), "Intel's, inside the window: kept as well");
    assert_eq!(got[1], (0xFED4_0000, 0xFED4_1000));
    assert_eq!(got[2], (0x1_8000_0000, 0x1_8000_2000), "a buffer above 4 GiB crossing a page");
}

#[test]
fn buffers_the_driver_would_not_use_are_left_out_but_the_control_area_kept() {
    for bad in [
        &[(CMD_SIZE, 0), (CMD_LOW, 0x1000), (CMD_HIGH, 0)][..],
        &[(CMD_SIZE, 0x2_0000), (CMD_LOW, 0x1000), (CMD_HIGH, 0)][..],
        &[(CMD_SIZE, 0x100), (CMD_LOW, 0), (CMD_HIGH, 0)][..],
        &[][..],
    ] {
        assert_eq!(reach(0xBFF7_0000, regs(bad)), [(0xBFF7_0000, 0xBFF7_1000)]);
    }
}

#[test]
fn a_span_that_would_wrap_is_dropped_not_wrapped() {
    let r = regs(&[(CMD_SIZE, 0x100), (CMD_LOW, 0xFFFF_FF80), (CMD_HIGH, 0xFFFF_FFFF)]);
    assert_eq!(reach(0xBFF7_0000, r).len(), 1);
}
