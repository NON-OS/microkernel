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

//! The wallets of the tests and the logs their payments and transfers make.

use shield_pool_chain::{PAY_TOPIC, TRANSFER_TOPIC};
use shield_pool_wallet::{Held, Pool, Session};
use shielded_pool_core::keys::Address;
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::transfer::{build, plan, Action, Intent, Speed};

use super::abi::{pay_data, transfer_data};
use super::{Node, POOL};

// Published BIP-39 test phrases.
pub const ALICE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
pub const BOB: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
pub const TOKEN: [u8; 20] = [0xa0; 20];
pub const HERE: Pool = Pool { chain_id: 31_337, address: POOL };

pub fn open(words: &str) -> Session {
    Session::open(words, HERE, 5).unwrap()
}

pub fn pays(node: &mut Node, block: u64, index: u64, to: &Session, asset: [u8; 20], units: u64) {
    let p = pay(&Address::parse(&to.address().unwrap()).unwrap(), &asset, units).unwrap();
    node.log(block, PAY_TOPIC, index, pay_data(&p.cm, &asset, &p.payment));
}

/// `from` settles `action` at `block`, as the pool would log it.
pub fn settles(node: &mut Node, block: u64, from: &Session, asset: [u8; 20], action: Action) {
    let (keys, view) = from.parts();
    let intent = Intent { asset, action, relay: 0, tip: 0, speed: Speed::Private };
    let built = build(keys, view, &plan(view, &intent).unwrap(), HERE, [0x99; 20]).unwrap();
    let index = view.tree().count();
    node.log(block, TRANSFER_TOPIC, index, transfer_data(&built.record, &built.idx));
}

pub fn held(asset: [u8; 20], spendable: u128, pending: u128, notes: u32) -> Held {
    Held { asset, spendable, pending, notes }
}

/// Three payments to alice and one to bob, in blocks of two pages.
pub fn paid_pool() -> (Node, Session, Session) {
    let (mut node, alice, bob) = (Node::default(), open(ALICE), open(BOB));
    pays(&mut node, 10, 0, &alice, ETH, 5);
    pays(&mut node, 10, 1, &bob, ETH, 3);
    pays(&mut node, 11, 2, &alice, TOKEN, 9);
    pays(&mut node, 12_000, 3, &alice, ETH, 7);
    (node, alice, bob)
}
