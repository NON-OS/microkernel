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

//! The two 0x accounts of one phrase: the open account sends the Ethereum
//! side's payments and a deposit, the settle account every other call of the
//! pool. Each signs with its own key, takes its own nonces, holds back its
//! own ETH, and is followed until its sends end.

use super::*;
use crate::wallet::send::sender::{
    follow_next, for_pool, is_settle_path, ours, signer, spendable, Sender, Signer,
    NO_SETTLE_ACCOUNT, SETTLE_IS_OPEN,
};

const POOL: [u8; 20] = [9; 20];
const OPEN: Signer = Signer { id: 11, address: ME };
const PAYS: Signer = Signer { id: 12, address: POOL };

fn from(who: [u8; 20], nonce: u64, tag: u8) -> Sent {
    Sent { from: who, eth_cost: 1_000 + u128::from(tag), ..sent(MAINNET, nonce, tag) }
}

#[test]
fn only_a_deposit_is_sent_from_the_open_account() {
    assert_eq!(for_pool(true), Sender::Open);
    assert_eq!(for_pool(false), Sender::Settle);
    assert_eq!(Sender::default(), Sender::Open, "every other transaction");
}

#[test]
fn a_settle_is_signed_with_the_pool_account_key() {
    assert_eq!(signer(Sender::Open, OPEN, Some(PAYS)), Ok(OPEN));
    assert_eq!(signer(Sender::Settle, OPEN, Some(PAYS)), Ok(PAYS));
    assert_eq!(signer(Sender::Settle, OPEN, Some(PAYS)).map(|s| s.id), Ok(12));
    assert_eq!(signer(Sender::Open, OPEN, None), Ok(OPEN), "a payment needs no settle account");
}

#[test]
fn no_settle_is_signed_without_a_pool_account_of_its_own() {
    assert_eq!(signer(Sender::Settle, OPEN, None), Err(NO_SETTLE_ACCOUNT));
    /* The open account switched to the settle account's path: one account
     * would then send on both sides, so nothing is signed. */
    let same = Signer { id: 13, address: ME };
    assert_eq!(signer(Sender::Settle, OPEN, Some(same)), Err(SETTLE_IS_OPEN));
}

#[test]
fn the_pool_account_is_account_1_and_never_listed() {
    assert!(is_settle_path(1, false));
    assert!(!is_settle_path(1, true), "account 1's own branch is an ordinary account");
    assert!(!is_settle_path(0, false));
    assert!(!is_settle_path(2, false));
}

#[test]
fn each_account_takes_its_own_nonces() {
    let mut l = Ledger::default();
    l.record(from(ME, 4, 1));
    l.record(from(POOL, 0, 2));
    l.record(from(POOL, 1, 3));
    assert_eq!(l.next_nonce(MAINNET, &ME, 4), Some(5), "a settle does not move the open one");
    assert_eq!(l.next_nonce(MAINNET, &POOL, 0), Some(2), "nor a payment the settle account's");
    assert_eq!(l.next_nonce(MAINNET, &POOL, 7), Some(7));
}

#[test]
fn each_account_holds_back_only_its_own_eth() {
    let mut l = Ledger::default();
    l.record(from(ME, 4, 1));
    l.record(from(POOL, 0, 2));
    assert_eq!(l.held(MAINNET, &ME, ETH).0, 1_001);
    assert_eq!(l.held(MAINNET, &POOL, ETH).0, 1_002);
    assert_eq!(spendable(Some(5_000), l.held(MAINNET, &POOL, ETH).0), Some(3_998));
    assert_eq!(spendable(Some(500), 1_002), Some(0), "never below nothing");
    assert_eq!(spendable(None, 0), None, "unread is not zero");
}

#[test]
fn each_account_is_followed_until_its_sends_end() {
    let mut l = Ledger::default();
    l.record(from(POOL, 0, 2));
    assert!(l.open(MAINNET, &ME).is_empty());
    assert_eq!(l.open(MAINNET, &POOL), vec![[2; 32]]);
    let pool = Some((&POOL, !l.open(MAINNET, &POOL).is_empty()));
    assert_eq!(follow_next(&ME, false, pool), Some(&POOL));
    assert_eq!(follow_next(&ME, true, pool), Some(&ME), "the open one first");
    assert_eq!(follow_next(&ME, false, Some((&POOL, false))), None);
    assert_eq!(follow_next(&ME, false, None), None);
    assert!(ours(&POOL, &ME, Some(&POOL)) && ours(&ME, &ME, Some(&POOL)));
    assert!(!ours(&[3; 20], &ME, Some(&POOL)));
    assert!(!ours(&POOL, &ME, None), "a settle account of other words");
}
