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

//! The claim slots settle proves `reproduced` from are the ones the compiler
//! placed: the two maps against the compiler layout of NoxReleaseRegistry,
//! the members against the struct and the constants registry_state declares.

use nonos_nox_config::{
    CLAIMS_SLOT, CLAIM_ATTESTERS, CLAIM_CHALLENGED, CLAIM_COUNTED, CLAIM_OPEN, CLAIM_STATE,
    CLAIM_UPHELD, MAX_ATTESTERS, QUORUM, WINDOW_END_SLOT,
};

const LAYOUT: &str = include_str!("fixtures/layout/NoxReleaseRegistry.json");
const STATE: &str = include_str!("../../../nox/vyper/src/registry_state.vy");

/// The slot `layout` gives `name`.
fn slot(name: &str) -> u64 {
    let at = LAYOUT.find(&format!("\"{name}\": {{")).unwrap_or_else(|| panic!("no {name}"));
    let entry = &LAYOUT[at..];
    let from = entry.find("\"slot\": ").unwrap() + 8;
    entry[from..].lines().next().unwrap().trim_end_matches(',').parse().unwrap()
}

/// The value of `NAME: constant(...) = value` in registry_state.
fn constant(name: &str) -> u64 {
    let line = STATE.lines().find(|l| l.starts_with(&format!("{name}: constant("))).unwrap();
    line.rsplit("= ").next().unwrap().trim().parse().unwrap()
}

/// The members of `struct Claim:`, comment lines left out.
fn claim_members() -> Vec<&'static str> {
    let body = STATE.split("\nstruct Claim:\n").nth(1).expect("struct");
    let lines = body.lines().take_while(|l| l.starts_with("    "));
    lines.filter(|l| !l.trim().starts_with('#')).map(|l| l.trim()).collect()
}

#[test]
fn the_claim_maps_sit_where_the_compiler_placed_them() {
    assert_eq!(slot("claims"), CLAIMS_SLOT);
    assert_eq!(slot("windowEnd"), WINDOW_END_SLOT);
}

#[test]
fn the_offsets_follow_the_struct_and_its_array_bound() {
    let members = claim_members();
    let at = |n: &str| members.iter().position(|m| m.split(':').next() == Some(n)).unwrap() as u8;
    assert_eq!(at("state"), CLAIM_STATE);
    assert_eq!(at("attesters"), CLAIM_ATTESTERS);
    assert_eq!(members[CLAIM_ATTESTERS as usize], "attesters: DynArray[bytes32, MAX_ATTESTERS]");
    assert_eq!(at("counted"), CLAIM_ATTESTERS + 1, "counted follows the attesters");
    assert_eq!(members.len(), usize::from(at("counted")) + 1, "and ends the struct");
    assert_eq!(constant("MAX_ATTESTERS"), MAX_ATTESTERS);
    let bound = u8::try_from(MAX_ATTESTERS).unwrap();
    assert_eq!(CLAIM_COUNTED, CLAIM_ATTESTERS + 1 + bound);
}

#[test]
fn the_states_and_quorum_are_those_registry_state_declares() {
    assert_eq!(constant("QUORUM"), QUORUM);
    assert_eq!(constant("OPEN"), u64::from(CLAIM_OPEN));
    assert_eq!(constant("CHALLENGED"), u64::from(CLAIM_CHALLENGED));
    assert_eq!(constant("UPHELD"), u64::from(CLAIM_UPHELD));
}
