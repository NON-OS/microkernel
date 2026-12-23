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

//! The claim rule over the keys a claim reaches, as the kernel runs it.

use super::boot_blocked_rule::claim_refused;

#[test]
fn a_claim_is_refused_when_anything_it_reaches_is_blocked() {
    let own = (1, 0xE1, 0);
    let vmd = (0, 0, 0x70);
    let only = |k: (u16, u8, u8)| move |x: (u16, u8, u8)| x == k;
    let no = |_: (u16, u8, u8)| false;
    assert!(claim_refused((own, vmd), &[], &[], |_| false, no).is_none());
    assert!(claim_refused((own, vmd), &[], &[], only(own), no).is_some(), "itself");
    let found = claim_refused((own, vmd), &[], &[], only(vmd), no);
    assert_eq!(found, Some(vmd), "its requester id, a VMD");
    let alias = (2, 0, 0);
    assert!(claim_refused((own, own), &[alias], &[], only((0, 2, 0)), no).is_some(), "an alias");
    let member = (3, 0x1F, 7);
    let found = claim_refused((own, own), &[], &[member], only((0, 3, 0xFF)), no);
    assert_eq!(found, Some((0, 3, 0xFF)), "a group member, named");
    assert!(
        claim_refused((own, own), &[alias], &[member], only((0, 9, 0)), no).is_none(),
        "none of them"
    );
}

#[test]
fn a_chipset_bridge_in_the_group_or_aliases_refuses_no_claim() {
    // Intel SATA at 00:1f.2 beside the LPC bridge at 00:1f.0, no ACS.
    let (sata, lpc) = ((0, 0, 0xFA), (0, 0, 0xF8));
    let all = |_: (u16, u8, u8)| true;
    let is_lpc = |k: (u16, u8, u8)| k == lpc;
    let blocked = |k: (u16, u8, u8)| k == lpc;
    assert!(
        claim_refused((sata, sata), &[(0, 0x1F, 0)], &[(0, 0x1F, 0)], blocked, is_lpc).is_none()
    );
    assert!(claim_refused((sata, sata), &[], &[(0, 0x1F, 0)], blocked, |_| false).is_some());
    assert!(
        claim_refused((lpc, lpc), &[], &[], all, is_lpc).is_some(),
        "the bridge itself still is"
    );
    assert!(
        claim_refused((sata, sata), &[], &[(0, 0x1F, 3)], all, is_lpc).is_some(),
        "another member"
    );
}

#[test]
fn the_claimed_function_itself_is_named_before_what_it_reaches() {
    let (own, member) = ((0, 3, 0), (3, 0x1F, 7));
    let all = |_: (u16, u8, u8)| true;
    let none = |_: (u16, u8, u8)| false;
    assert_eq!(claim_refused((own, own), &[], &[member], all, none), Some(own));
}
