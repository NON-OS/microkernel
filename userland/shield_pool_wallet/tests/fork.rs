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

//! The pool of mainnet, its real contract, on a local fork: a deposit of ETH
//! and of NOX, an insert, a private payment, a withdrawal, a payout that is
//! refused and claimed, and the account read again from its words alone.
//!
//! NOX_SHIELD_NODE names the node, on the loopback of this machine, as
//! tools/nonos_qemu/pool_run.sh starts it. Every transaction is sent to that
//! node; a node of another chain than 31337 is refused before the first.

#[path = "fork/node.rs"]
mod node;

use node::Fork;
use nonos_nox_config::{address, Contract, MAINNET_SHIELD_POOL};
use shield_pool_wallet::{claim, owed, prove, Built, Chain, Pool, Session};
use shielded_pool_core::note::{Asset, ETH};

const HERE: Pool = Pool { chain_id: node::CHAIN, address: MAINNET_SHIELD_POOL.address };
/// The account that pays in and sends each settle.
const SENDER: [u8; 20] = [0x5e; 20];
const PAID_TO: [u8; 20] = [0x71; 20];
/// A contract that refuses ETH until its code is replaced.
const REFUSES: [u8; 20] = [0x72; 20];
// Published BIP-39 test phrases. What others may have paid them on mainnet is
// counted before each move.
const PAYER: &str =
    "letter advice cage absurd amount doctor acoustic avoid letter advice cage above";
const PAYEE: &str = "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong";

fn open(words: &str) -> Session {
    Session::open(words, HERE, MAINNET_SHIELD_POOL.block).expect("a session")
}

fn sync(session: &mut Session, fork: &mut Fork) {
    session.sync(fork, &|_, _| {}).expect("the pool read to the head");
}

/// What `session` can spend of `asset`, and what waits to be inserted.
fn held(session: &Session, asset: Asset) -> (u128, u128) {
    let row = session.held().into_iter().find(|h| h.asset == asset);
    row.map_or((0, 0), |h| (h.spendable, h.pending))
}

fn total(session: &Session, asset: Asset) -> u128 {
    let (spendable, pending) = held(session, asset);
    spendable + pending
}

/// Proves `built` and sends its settle from the sender it was built for.
fn settle(session: &mut Session, fork: &mut Fork, built: Built) {
    let proved = prove(built, &|_| {}).expect("a proof");
    let call = session.settle(&proved, SENDER).expect("a settle call");
    fork.send(SENDER, &call);
    sync(session, fork);
}

fn deposit(session: &mut Session, fork: &mut Fork, asset: Asset, units: u64) {
    let before = held(session, asset);
    let unit = shield_pool_wallet::unit(fork, &HERE.address, &asset).expect("a unit");
    let made = session.deposit(&asset, units, unit).expect("a deposit");
    if let Some(approve) = &made.approve {
        fork.send(SENDER, approve);
    }
    fork.send(SENDER, &made.pay);
    sync(session, fork);
    assert_eq!(held(session, asset), (before.0, before.1 + u128::from(units)), "it waits");
}

/// Inserts until nothing of `asset` waits.
fn insert_all(session: &mut Session, fork: &mut Fork, asset: Asset) {
    for _ in 0..8 {
        if held(session, asset).1 == 0 {
            return;
        }
        let built = session.insert(&asset, SENDER).expect("an insert");
        settle(session, fork, built);
    }
    panic!("payments still wait after eight inserts");
}

#[test]
#[ignore = "needs a local fork of mainnet: tools/nonos_qemu/pool_run.sh"]
fn the_pool_of_mainnet_takes_every_move_of_the_wallet() {
    let mut fork = Fork::from_env();
    let nox = address(1, Contract::NoxToken).expect("NOX on mainnet");
    fork.holds_the_pinned_code(&MAINNET_SHIELD_POOL);
    fork.fund(SENDER);
    fork.give_nox(&nox, SENDER);
    let (mut payer, mut payee) = (open(PAYER), open(PAYEE));
    sync(&mut payer, &mut fork);
    sync(&mut payee, &mut fork);
    let unit = shield_pool_wallet::unit(&mut fork, &HERE.address, &ETH).expect("a unit");

    deposit(&mut payer, &mut fork, ETH, 900);
    insert_all(&mut payer, &mut fork, ETH);
    deposit(&mut payer, &mut fork, nox, 40);
    insert_all(&mut payer, &mut fork, nox);

    let (mine, theirs) = (total(&payer, ETH), total(&payee, ETH));
    let to = payee.address().expect("an address");
    let built = payer.send(&to, &ETH, 300, SENDER).expect("a private payment");
    settle(&mut payer, &mut fork, built);
    sync(&mut payee, &mut fork);
    assert_eq!((total(&payer, ETH), total(&payee, ETH)), (mine - 300, theirs + 300));

    let before = fork.balance(PAID_TO);
    let built = payer.withdraw(PAID_TO, &ETH, 200, SENDER).expect("a withdrawal");
    settle(&mut payer, &mut fork, built);
    assert_eq!(fork.balance(PAID_TO), before + 200 * unit, "paid whole: the pool takes no fee");

    claims(&mut payer, &mut fork, unit);

    let mut again = open(PAYER);
    sync(&mut again, &mut fork);
    assert_eq!(again.held(), payer.held(), "the words alone bring it back");
    assert_eq!(again.received().0, payer.received().0);
}

/// A withdrawal its receiver refuses is kept by the pool, the wallet finds it
/// from its own logs, and the claim it makes pays the receiver.
fn claims(payer: &mut Session, fork: &mut Fork, unit: u128) {
    fork.set_code(REFUSES, "0x60006000fd");
    let payee = (REFUSES, ETH);
    let kept = |fork: &mut Fork| owed(fork, &HERE.address, &payee).expect("a figure");
    assert!(!payer.payees(&[SENDER], &[ETH]).contains(&payee), "not withdrawn to yet");
    let was = kept(fork);
    let built = payer.withdraw(REFUSES, &ETH, 100, SENDER).expect("a withdrawal");
    settle(payer, fork, built);
    assert_eq!(payer.payees(&[SENDER], &[ETH]).last(), Some(&payee), "asked from now on");
    assert_eq!(kept(fork), was + 100 * unit, "kept for its receiver");
    let call = claim(&HERE, &payee).expect("a claim");
    fork.refuses(SENDER, &call);
    fork.set_code(REFUSES, "0x00");
    let before = fork.balance(REFUSES);
    fork.send(SENDER, &call);
    assert_eq!((kept(fork), fork.balance(REFUSES)), (0, before + was + 100 * unit));
    fork.refuses(SENDER, &call);
}

/// A node that is not the local fork is never sent anything.
#[test]
fn only_a_loopback_node_is_taken() {
    for url in ["http://127.0.0.1:8545", "http://localhost:8761"] {
        assert!(node::loopback(url).is_some(), "{url}");
    }
    for url in [
        "https://127.0.0.1:8545",
        "http://127.0.0.1",
        "http://10.0.0.1:8545",
        "http://localhost.example:80",
        "http://127.0.0.1:8545@example.com:80",
    ] {
        assert!(node::loopback(url).is_none(), "{url}");
    }
    let _: fn(&mut Fork, &[u8]) -> Result<Vec<u8>, String> = <Fork as Chain>::ask;
}
