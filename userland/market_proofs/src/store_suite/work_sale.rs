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
//! A work sale on the card of the store (nox/package/contracts/spec/
//! INSTALL-GATE.md): For sale until this machine has bought it, handed to
//! the wallet by Enter, its gates asked again while the wallet buys, and
//! installed like any listing once the market reads the purchase.

use nonos_market_proto::{BondCode, Readiness};

use super::fixture::listing;
use crate::store::fill_order::{recheck, BUY_RECHECKS, RECHECK_MS};
use crate::store::listing::Listing;
use crate::store::price::{price_line, Price, WORK};
use crate::store::purchase_said::{by_wallet, ordered, to_buy};
use crate::store::verdict::{Verdict, BOND_GATE};

fn gates(failing: &[usize], bond: BondCode) -> Readiness {
    let mut gates = [true; 11];
    failing.iter().for_each(|i| gates[*i] = false);
    Readiness { install_ready: failing.is_empty(), gates, bond }
}

fn sale(trusted: bool, r: Readiness) -> Listing {
    let mut l = listing(b"linux.tool", b"Tool");
    let p = Price {
        mode: WORK,
        unit: b"install",
        unit_price: 5,
        payee: [0; 20],
        trusted,
        chain_id: nonos_nox_config::SEPOLIA,
    };
    (l.known.price, l.known.readiness) = (Some(p), Some(r));
    l
}

#[test]
fn not_bought_is_for_sale_and_nothing_else_is() {
    let unbought = gates(&[BOND_GATE], BondCode::NotBought);
    assert!(Verdict::of(&unbought) == Verdict::ToBuy);
    let also = gates(&[BOND_GATE, 6], BondCode::NotBought);
    assert!(Verdict::of(&also) == Verdict::Blocked, "another gate fails too");
    let differs = gates(&[BOND_GATE], BondCode::WorkDiffers);
    assert!(Verdict::of(&differs) == Verdict::Blocked);
    assert!(Verdict::of(&gates(&[], BondCode::Active)) == Verdict::Ready, "bought");
    assert!(Verdict::ToBuy.sentence().starts_with(b"For sale"));
}

#[test]
fn enter_hands_an_unbought_trusted_sale_to_the_wallet_and_installs_a_bought_one() {
    let unbought = gates(&[BOND_GATE], BondCode::NotBought);
    assert!(by_wallet(&sale(true, unbought)) && to_buy(&sale(true, unbought)));
    assert!(!by_wallet(&sale(false, unbought)), "a price its payee has not confirmed");
    assert!(!by_wallet(&sale(true, gates(&[], BondCode::Active))), "bought: it installs");
    assert!(!ordered(&sale(true, unbought)), "no escrow order to follow");
    let line = price_line(&sale(true, unbought).known.price.unwrap());
    assert_eq!(line, b"0.000000000000000005 NOX per install, bought once from the meter");
}

#[test]
fn the_gates_are_asked_again_while_the_wallet_buys_and_stop_once_bought() {
    let mut l = sale(true, gates(&[BOND_GATE], BondCode::NotBought));
    recheck(&mut l.known, 0);
    assert_eq!(l.known.recheck_at, None, "not bought, not buying: nothing to ask");
    l.known.buying = true;
    for n in 1..=BUY_RECHECKS {
        recheck(&mut l.known, 0);
        assert_eq!((l.known.recheck_at, l.known.rechecks), (Some(RECHECK_MS), n));
    }
    recheck(&mut l.known, 0);
    assert_eq!(l.known.recheck_at, None, "three minutes at most");
    assert!(u64::from(BUY_RECHECKS) * RECHECK_MS <= 180_000);
    l.known.rechecks = 0;
    l.known.readiness = Some(gates(&[], BondCode::Active));
    recheck(&mut l.known, 0);
    assert_eq!(l.known.recheck_at, None, "bought: ready, nothing to ask");
}
