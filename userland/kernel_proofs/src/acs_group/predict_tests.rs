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

//! The ACS words a claim check reads without writing: for every layout,
//! capability and control, what `predicted` says is what `words` leaves
//! once its write takes, and the registers are not touched.

use std::cell::RefCell;

use super::acs_layout::Layout;
use super::acs_rule::{FUNCTION, PORT};
use super::acs_words::predicted;
use super::words_tests::{read, Regs};

#[test]
fn the_prediction_is_what_turning_on_leaves() {
    for layout in [Layout::Standard, Layout::SptDword, Layout::Rciep] {
        for cap in [0u16, PORT, FUNCTION, PORT | FUNCTION] {
            for ctrl in [0u16, FUNCTION] {
                for needed in [PORT, FUNCTION] {
                    let start = [0, u32::from(cap) | u32::from(ctrl) << 16, u32::from(ctrl)];
                    let regs = Regs { r: RefCell::new(start), ro_cap: false };
                    let rd = |o: u16| start[usize::from(o / 4)];
                    let guess = predicted(layout, needed, true, rd);
                    let after = read(&regs, layout, needed);
                    assert_eq!(guess, after, "{layout:?} cap {cap:#x} ctrl {ctrl:#x}");
                }
            }
        }
    }
}

#[test]
fn no_capability_reads_as_none_and_an_rciep_as_all_needed() {
    let rd = |_: u16| u32::MAX;
    assert_eq!(predicted(Layout::Standard, PORT, false, rd), None);
    assert_eq!(predicted(Layout::Rciep, PORT, false, rd), Some((PORT, PORT)));
}

#[test]
fn the_claim_check_walks_with_reads_alone() {
    let flat = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let gates = flat(include_str!("../../../../src/hardware/broker/confine/gates.rs"));
    let at = &gates[gates.find("fnreach_places(").expect("reach_places")..];
    let body = &at[..at.find("fnreach(device_id:u64)").expect("the next fn")];
    assert!(body.contains("acs::reach_read_only(device_id)"));
    assert!(body.contains("return(r.aliases,r.group.iter().map(|m|m.at).collect());"), "places");
    assert!(!body.contains("reach(device_id)"), "the walk that turns ACS on");
    let acs = flat(include_str!("../../../../src/hardware/broker/confine/acs.rs"));
    assert!(acs.contains(
        "fnreach_read_only(device_id:u64)->Option<Reach>{reach_with(device_id,redirect_read)}"
    ));
}
