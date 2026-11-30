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

//! Families shared by any one ID, and family-ids lines repeated or of unknown format.

use super::{with_family, FAMILY};
use crate::directory::microdesc::parse;
use crate::path::{candidates, Family, Position, Taken};
use crate::sha256::digest as sha256;
use crate::tests::path_pool::flat;

#[test]
fn families_are_shared_by_any_one_id() {
    let a = with_family([10, 1, 0, 1], 1, &[1, 2]);
    let b = with_family([10, 2, 0, 1], 2, &[3, 2]);
    let c = with_family([10, 3, 0, 1], 3, &[4]);
    assert!(a.family.shares(&b.family));
    assert!(!a.family.shares(&c.family));
    assert!(!Family::NONE.shares(&Family::NONE), "no family is not one family");
    let pool = alloc::vec![b.clone(), c.clone()];
    let (left, _) = candidates(&pool, &flat(), Position::Middle, &[Taken::hop(&a)]);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].address, c.address);
}

#[test]
fn a_repeated_family_ids_line_adds_and_unknown_formats_count() {
    let body = b"onion-key\nntor-onion-key 4+6rC9qFEi7J/G1dwltvIax8MWBJggzwUa685PIdPRE\nfamily-ids ed25519:cagGVCNHwlHnE5Ozbdqm4mCBatPwOHKl2tUBW8FelVs\nfamily-ids future:opaque ed25519:cagGVCNHwlHnE5Ozbdqm4mCBatPwOHKl2tUBW8FelVs\nid ed25519 Ov/jg2ECaNoCblRziMr2kz041kPpwlbV+jGnneI+8SU\n";
    let micro = parse(body).expect("parses");
    assert_eq!(micro.family_ids, alloc::vec![sha256(FAMILY), sha256(b"future:opaque")]);
}
