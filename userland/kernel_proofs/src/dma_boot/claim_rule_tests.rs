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
    assert!(!claim_refused(own, vmd, &[], &[], |_| false));
    assert!(claim_refused(own, vmd, &[], &[], only(own)), "itself");
    assert!(claim_refused(own, vmd, &[], &[], only(vmd)), "its requester id, a VMD");
    let alias = (2, 0, 0);
    assert!(claim_refused(own, own, &[alias], &[], only((0, 2, 0))), "an alias");
    let member = (3, 0x1F, 7);
    assert!(claim_refused(own, own, &[], &[member], only((0, 3, 0xFF))), "a group member");
    assert!(!claim_refused(own, own, &[alias], &[member], only((0, 9, 0))), "none of them");
}
