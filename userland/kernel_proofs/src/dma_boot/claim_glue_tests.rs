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
//! refused once the caller is admitted and before anything is entered,
//! keyed as the pass keys it, and nothing is read when nothing is blocked.

const CLAIM: &str = include_str!("../../../../src/hardware/broker/claim/claim.rs");
const BLOCKED: &str = include_str!("../../../../src/hardware/broker/claim/boot_blocked.rs");
const FACADE: &str = include_str!("../../../../src/arch/dma_boot_pass.rs");

fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn a_claim_on_a_blocked_function_is_refused_before_it_is_entered() {
    let claim = flat(CLAIM);
    let refuse = "ifsuper::boot_blocked::boot_blocked(device_id){returnErr(ClaimError::Refused);}";
    let at = claim.find(refuse).expect("the refusal");
    assert!(at > claim.find("hold::admits(pid,device_id)?;").expect("admits"));
    assert!(at < claim.find("super::enter::enter(").expect("enter"));
}

#[test]
fn the_claim_asks_the_rule_over_everything_it_reaches() {
    let text = flat(BLOCKED);
    let body = &text[text.find("pub(super)fnboot_blocked(").expect("boot_blocked")..];
    // Pinned whole: an answer given before the rule is asked is seen.
    assert!(body.starts_with(
        "pub(super)fnboot_blocked(device_id:u64)->bool{\
         if!any_blocked(){returnfalse;}\
         letSome(h)=pci_index::lookup(device_id)else{returnfalse};\
         leta=h.address;\
         letown=(a.segment,a.bus,(a.device<<3)|(a.function&7));\
         letr=crate::drivers::pci::vmd::dma_requester(a);\
         letrequester=(r.segment,r.bus,(r.device<<3)|(r.function&7));\
         let(aliases,group)=crate::hardware::broker::confine::reach_places(device_id);\
         letchipset=crate::boot::handoff::chipset_bridge;\
         letSome((segment,bus,devfn))=\
         claim_refused((own,requester),&aliases,&group,blocked,chipset)\
         else{returnfalse;};"
    ));
    // The record the boot pass kept is the one asked, through the arch layer.
    assert!(text.contains("usecrate::arch::dma_boot_pass::{any_blocked,blocked};"));
    assert!(flat(FACADE).contains(
        "#[cfg(target_arch=\"x86_64\")]pubusesuper::x86_64::dma_pass::kept::{any_blocked,blocked};"
    ));
}
