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

//! A private payment built and proved by the session, its settle call,
//! and what the session refuses to build.

mod support;

use shield_pool_chain::TRANSFER_TOPIC;
use shield_pool_wallet::{prove, Gas, Stop};
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use stark8::keccak::keccak256;
use support::abi::transfer_data;
use support::world::{held, paid_pool, settles, TOKEN};
use support::POOL;

const SENDER: [u8; 20] = [0x5e; 20];

#[test]
fn a_payment_is_refused_until_its_notes_are_in_the_tree_then_proved_and_read() {
    let (mut node, mut alice, mut bob) = paid_pool();
    alice.sync(&mut node, &|_, _| {}).unwrap();
    let to = bob.address().unwrap();
    // Pending notes are not inputs: a private payment spends notes of the tree.
    assert_eq!(alice.send(&to, &ETH, 4, SENDER).err(), Some(Stop::Funds));
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.send(&to, &ETH, 13, SENDER).err(), Some(Stop::Funds));
    assert_eq!(alice.send("nox1notanaddress", &ETH, 4, SENDER).err(), Some(Stop::Address));
    assert_eq!(alice.send(&to, &ETH, 0, SENDER).err(), Some(Stop::Amount));

    let built = alice.send(&to, &ETH, 4, SENDER).unwrap();
    let proved = prove(built, &|_| {}).unwrap();
    assert_eq!((proved.payee, proved.record.len()), (SENDER, 1506));
    let call = alice.settle(&proved, SENDER).unwrap();
    assert_eq!((call.to, call.value), (POOL, 0));
    assert_eq!(call.data[..4], keccak256(b"settle(bytes,bytes,address,uint256[])")[..4]);
    assert!(call.data.len() > proved.proof.len());

    node.log(12_002, TRANSFER_TOPIC, 1, transfer_data(&proved.record, &proved.idx));
    alice.sync(&mut node, &|_, _| {}).unwrap();
    bob.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.held(), [held(ETH, 8, 0, 2), held(TOKEN, 9, 0, 1)]);
    assert_eq!(bob.held(), [held(ETH, 7, 0, 2)]);
}

#[test]
fn a_withdrawal_is_built_for_its_sender_or_as_an_operation_that_pays_its_own_gas() {
    let (mut node, mut alice, _) = paid_pool();
    alice.sync(&mut node, &|_, _| {}).unwrap();
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    let built = alice.withdraw([0x77; 20], &ETH, 10, SENDER).unwrap();
    assert_eq!(built.payee, SENDER);
    // At 1 wei a gas the operation can cost 7,800,000 wei: one unit of relay.
    let gas = Gas::withdrawal(1, 1);
    let built = alice.withdraw_by_operation([0x77; 20], &ETH, 10, gas).unwrap();
    // The payee binds the gas fields: a copy with other gas proves nothing.
    assert_eq!(built.payee, gas.payee());
    // 12 units held: 12 and its one unit of relay are one too many.
    assert_eq!(alice.withdraw_by_operation([0x77; 20], &ETH, 12, gas).err(), Some(Stop::Funds));
    assert!(alice.insert(&ETH, SENDER).is_ok());

    let proved = prove(built, &|_| {}).unwrap();
    let call = alice.operation(&proved, gas, SENDER).unwrap();
    assert_eq!((call.to, call.value), (shielded_pool_core::account::ENTRY_POINT, 0));
    let handle_ops =
        b"handleOps((address,uint256,bytes,bytes,bytes32,uint256,bytes32,bytes,bytes)[],address)";
    assert_eq!(call.data[..4], keccak256(handle_ops)[..4]);
    assert_eq!(call.data[48..68], SENDER);
    // Gas fields other than the proof binds are refused, and so is a
    // settle of it by an account that is not its payee: its relay is paid
    // only to the sender of the call.
    assert_eq!(
        alice.operation(&proved, Gas::withdrawal(1 << 40, 1), SENDER).err(),
        Some(Stop::Build)
    );
    assert_eq!(alice.settle(&proved, SENDER).err(), Some(Stop::Build));
    // A transfer proved for a sender is not an operation.
    let direct = prove(alice.withdraw([0x77; 20], &ETH, 10, SENDER).unwrap(), &|_| {}).unwrap();
    assert_eq!(alice.operation(&direct, gas, SENDER).err(), Some(Stop::Build));
}
