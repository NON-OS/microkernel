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

//! The reasons line: the first failed gate named, the bond said as
//! "checking" while the store still asks and "could not be read" after,
//! only while unread; a bond read and failed is named by its code (v1.4.35);
//! nothing for a listing that is ready.

use nonos_market_proto::{BondCode, Readiness};

use crate::store::gate_by::By;
use crate::store::reasons::{reason, BOND_UNREAD, CHECKING};
use crate::store::verdict::BOND_GATE;

fn failing(gates: &[usize]) -> Readiness {
    let mut all = [true; 11];
    gates.iter().for_each(|i| all[*i] = false);
    Readiness { install_ready: gates.is_empty(), gates: all, bond: BondCode::Unread }
}

#[test]
fn the_first_failed_gate_is_named() {
    assert_eq!(reason(&failing(&[]), false, By::Operator), None);
    assert_eq!(
        reason(&failing(&[4]), false, By::Operator),
        Some(&b"It is built for another kind of machine"[..])
    );
    assert_eq!(
        reason(&failing(&[6, 4]), false, By::Operator),
        reason(&failing(&[4]), false, By::Operator),
        "the first, not the last"
    );
    for i in 0..10 {
        let said = reason(&failing(&[i]), true, By::Operator).unwrap();
        assert!(!said.is_empty() && said != CHECKING && said != BOND_UNREAD, "gate {i}");
    }
}

#[test]
fn the_bond_is_checking_while_asked_and_unread_after() {
    assert_eq!(reason(&failing(&[BOND_GATE]), true, By::Operator), Some(CHECKING));
    assert_eq!(reason(&failing(&[BOND_GATE]), false, By::Operator), Some(BOND_UNREAD));
    assert_eq!(BOND_UNREAD, b"Seller's bond could not be read");
}

#[test]
fn a_bond_read_and_failed_says_why_and_is_never_unread() {
    let mut r = failing(&[BOND_GATE]);
    r.bond = BondCode::BelowMinimum;
    let said = Some(&b"Seller's bond is below the market's minimum"[..]);
    assert_eq!(
        (reason(&r, true, By::Operator), reason(&r, false, By::Operator)),
        (said, said),
        "no checking"
    );
    for b in 3..9 {
        r.bond = nonos_market_proto::BondCode::from_byte(b).unwrap();
        assert!(reason(&r, false, By::Operator).is_some_and(|s| s != BOND_UNREAD && s != CHECKING));
    }
}

#[test]
fn a_chain_listing_names_the_chain_on_its_first_failed_gate() {
    let chain = |gates: &[usize]| reason(&failing(gates), false, By::Chain);
    assert_eq!(chain(&[3, 5]), Some(&b"Bonded machines have not reproduced it yet"[..]));
    assert_eq!(chain(&[0]), Some(&b"No proven registry row on chain holds it yet"[..]));
    assert_eq!(chain(&[4]), reason(&failing(&[4]), false, By::Operator), "other gates alike");
    let vouched = reason(&failing(&[3]), false, By::ThisMachine);
    assert_eq!(vouched, reason(&failing(&[3]), false, By::Operator), "a vouch passes, never fails");
}
