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

//! The calls of a deposit, the unit of a token as the pool counts it, and
//! the payment found again in the log the pool emits for it. A token with
//! no readable `decimals()` is refused, as the pool refuses it.

mod support;

use shield_pool_chain::PAY_TOPIC;
use shield_pool_wallet::{stake, unit, Stop};
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use stark8::keccak::keccak256;
use support::abi::pay_data;
use support::world::{held, open, paid_pool, settles, ALICE, TOKEN};
use support::{Node, POOL};

fn selector(signature: &str) -> Vec<u8> {
    keccak256(signature.as_bytes())[..4].to_vec()
}

#[test]
fn an_eth_deposit_is_one_call_that_sends_exactly_the_amount() {
    let alice = open(ALICE);
    let d = alice.deposit(&ETH, 1_000_000, 1_000_000_000).unwrap();
    assert_eq!(d.approve, None);
    assert_eq!(d.cost, 1_000_000_000_000_000);
    assert_eq!((d.pay.to, d.pay.value), (POOL, d.cost));
    assert_eq!(d.pay.data[..4], selector("pay(address,uint256,uint256[4],bytes)"));
    assert_eq!(alice.deposit(&ETH, 0, 1_000_000_000).err(), Some(Stop::Amount));
    assert_eq!(alice.deposit(&ETH, 1 << 61, 1_000_000_000).err(), Some(Stop::Amount));
}

#[test]
fn a_token_deposit_approves_exactly_what_the_pool_takes() {
    let alice = open(ALICE);
    // 25 USDC at 1,000 base units a unit: 25,000 units.
    let d = alice.deposit(&TOKEN, 25_000, 1_000).unwrap();
    assert_eq!((d.cost, d.pay.value), (25_000_000, 0));
    let approve = d.approve.unwrap();
    assert_eq!((approve.to, approve.value), (TOKEN, 0));
    let mut want = selector("approve(address,uint256)");
    want.extend([0u8; 12]);
    want.extend(POOL);
    want.extend([0u8; 16]);
    want.extend(25_000_000u128.to_be_bytes());
    assert_eq!(approve.data, want);
}

#[test]
fn the_payment_of_a_deposit_is_found_in_its_log_and_spent_after_the_insert() {
    let (mut node, mut alice, _) = paid_pool();
    let d = alice.deposit(&ETH, 40, 1_000_000_000).unwrap();
    // The pool logs the commitment, the asset and the payment of the call.
    let payment = &d.pay.data[d.pay.data.len() - 1216..][..1186];
    node.log(12_002, PAY_TOPIC, 4, pay_data(&d.cm, &ETH, payment));
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.held(), [held(ETH, 0, 52, 3), held(TOKEN, 0, 9, 1)]);
    // An insert names the four oldest waiting notes, whoever owns them: the
    // first takes the payments before the deposit, the second the deposit.
    settles(&mut node, 12_003, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.held(), [held(ETH, 12, 40, 3), held(TOKEN, 9, 0, 1)]);
    settles(&mut node, 12_004, &alice, ETH, Action::Insert);
    alice.sync(&mut node, &|_, _| {}).unwrap();
    assert_eq!(alice.held(), [held(ETH, 52, 0, 3), held(TOKEN, 9, 0, 1)]);
}

#[test]
fn the_unit_of_a_token_is_what_the_pool_stored_or_will_store() {
    let mut node = Node::default();
    assert_eq!(unit(&mut node, &POOL, &ETH), Ok(1_000_000_000));
    assert_eq!(node.asked.len(), 0);
    node.unit_of = 1_000;
    assert_eq!(unit(&mut node, &POOL, &TOKEN), Ok(1_000));
    node.unit_of = 0;
    for (decimals, want) in
        [(Some(6), Ok(1_000)), (Some(18), Ok(1_000_000_000)), (None, Err(Stop::Asset))]
    {
        node.decimals = decimals;
        assert_eq!(unit(&mut node, &POOL, &TOKEN), want, "{decimals:?}");
    }
    node.decimals = Some(37);
    assert_eq!(unit(&mut node, &POOL, &TOKEN), Err(Stop::Asset));
}

#[test]
fn the_stake_of_the_pool_counts_only_while_it_is_locked_in() {
    let mut node = Node::default();
    assert_eq!(stake(&mut node, &POOL), Ok(0));
    node.stake = (1, 1_000_000_000_000_000_000, 0);
    assert_eq!(stake(&mut node, &POOL), Ok(1_000_000_000_000_000_000));
    // A stake on its way out is no stake to a bundler.
    node.stake = (1, 1_000_000_000_000_000_000, 1_800_000_000);
    assert_eq!(stake(&mut node, &POOL), Ok(0));
    node.stake = (0, 5, 0);
    assert_eq!(stake(&mut node, &POOL), Ok(0));
    node.fail_at = Some(node.asked.len() + 1);
    assert!(matches!(stake(&mut node, &POOL), Err(Stop::Chain(_))));
}
