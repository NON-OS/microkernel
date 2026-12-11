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
//! On the work market the publish of a release is bound to the bonded machine
//! typed on the screen: its id is the bondId of the row, and the call is built
//! only once machineOf shows the machine active and operated by this
//! account, as publish on NoxListingRegistry requires.

use nonos_marketplace_abi::SettleMode;

use super::fixture::{entry, K, ME};
use super::intents_release::URI;
use crate::intent::{active, publish_of, Machine, Publisher, Why};

pub(super) const MACHINE: [u8; 32] = [0x4d; 32];

/// The twelve words of machineOf for a machine `operator` runs with `status`.
pub(super) fn machine_of(operator: &[u8; 20], status: u8) -> Vec<[u8; 32]> {
    let mut w = vec![[0u8; 32]; 12];
    w[0][12..].copy_from_slice(operator);
    w[3][31] = status;
    w
}

fn bond_of(m: Machine) -> Result<[u8; 32], Why> {
    let calls = publish_of(&K, &entry(SettleMode::Escrow), &ME, 1, URI, Some(&m))?;
    match calls.as_slice() {
        [Publisher::Publish { bond_id, .. }] => Ok(*bond_id),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_row_is_bound_to_the_machine_this_account_operates() {
    let words = machine_of(&ME, 1);
    assert!(active(&words));
    assert_eq!(bond_of(Machine { id: Some(MACHINE), words: Some(&words) }), Ok(MACHINE));
    let listing = publish_of(&K, &entry(SettleMode::Escrow), &ME, 1, URI, None).unwrap();
    let Publisher::Publish { bond_id, .. } = &listing[0] else { panic!() };
    assert_ne!(*bond_id, MACHINE, "the Listing market keeps the bond of the entry");
}

#[test]
fn no_machine_an_unread_one_an_inactive_one_or_anothers_is_refused() {
    let ours = machine_of(&ME, 1);
    assert_eq!(bond_of(Machine { id: None, words: Some(&ours) }), Err(Why::NoMachine));
    assert_eq!(bond_of(Machine { id: Some(MACHINE), words: None }), Err(Why::MachineUnread));
    for status in [0, 2, 3, 4] {
        let words = machine_of(&ME, status);
        let m = Machine { id: Some(MACHINE), words: Some(&words) };
        assert_eq!(bond_of(m), Err(Why::MachineInactive), "status {status}");
    }
    let theirs = machine_of(&[0x12; 20], 1);
    let m = Machine { id: Some(MACHINE), words: Some(&theirs) };
    assert_eq!(bond_of(m), Err(Why::NotOperator));
    let mut dirty = machine_of(&ME, 1);
    dirty[0][0] = 1;
    let m = Machine { id: Some(MACHINE), words: Some(&dirty) };
    assert_eq!(bond_of(m), Err(Why::NotOperator), "an operator word read strictly");
}

#[test]
fn the_entrys_own_checks_come_before_the_machines() {
    let words = machine_of(&ME, 1);
    let m = Machine { id: Some(MACHINE), words: Some(&words) };
    let other = publish_of(&K, &entry(SettleMode::Escrow), &[0x12; 20], 1, URI, Some(&m));
    assert_eq!(other, Err(Why::Entry(crate::publisher::Refused::NotPayee)));
}
