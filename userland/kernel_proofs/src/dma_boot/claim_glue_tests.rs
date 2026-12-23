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

//! The broker's claim read as text: a function the boot pass blocked is
//! refused before anything is entered, keyed as the pass keys it.

const CLAIM: &str = include_str!("../../../../src/hardware/broker/claim/claim.rs");
const BLOCKED: &str = include_str!("../../../../src/hardware/broker/claim/boot_blocked.rs");

fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn a_claim_on_a_blocked_function_is_refused_before_it_is_entered() {
    let claim = flat(CLAIM);
    let refuse = "ifsuper::boot_blocked::boot_blocked(device_id){returnErr(ClaimError::Refused);}";
    let at = claim.find(refuse).expect("the refusal");
    assert!(at < claim.find("hold::admits(pid,device_id)?;").expect("admits"));
    assert!(at < claim.find("super::enter::enter(").expect("enter"));
}

#[test]
fn the_claim_asks_the_pass_record_by_segment_bus_and_devfn() {
    let text = flat(BLOCKED);
    assert!(text.contains("letkey=(a.segment,a.bus,(a.device<<3)|(a.function&7));"));
    assert!(text.contains(
        "#[cfg(target_arch=\"x86_64\")]returncrate::arch::x86_64::dma_pass::kept::blocked(key);"
    ));
}
