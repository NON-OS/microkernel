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

//! A purchase is read only on the network the wallet is on; one named on
//! another is refused before the market is asked, naming the network to pick.

use nonos_payment_proto::Names;

use crate::order::network_said::{on_network, on_switch, sold, sold_on};
use crate::order::reading_step::{call, Reading};
use crate::wallet::chain::{MAINNET, SEPOLIA};

/// The local test chain of nonos_nox_config, here without its devnet feature.
const DEVNET: u64 = 31_337;

#[test]
fn a_purchase_on_the_network_picked_reads_on() {
    assert_eq!(on_network(SEPOLIA.id, SEPOLIA.id), Ok(()));
    assert_eq!(on_network(MAINNET.id, MAINNET.id), Ok(()));
    assert_eq!(on_network(DEVNET, DEVNET), Ok(()));
}

#[test]
fn a_purchase_on_another_network_says_which_to_pick_or_that_none_sells() {
    for (named, here) in [(SEPOLIA.id, MAINNET.id), (MAINNET.id, SEPOLIA.id)] {
        let why = on_network(named, here).unwrap_err();
        assert_eq!(why.contains("then buy again"), sold_on(named), "{why}");
        assert_eq!(why.contains("no market contract"), !sold_on(named), "{why}");
        assert_eq!(sold(named).is_ok(), sold_on(named));
    }
}

#[test]
fn a_network_the_wallet_does_not_offer_buys_nothing() {
    let why = on_network(424_242, SEPOLIA.id).unwrap_err();
    assert!(why.contains("no market contract") && why.contains("nothing was bought"), "{why}");
}

#[cfg(feature = "dev-chain")]
#[test]
fn a_dev_chain_purchase_asks_for_the_local_dev_chain() {
    let why = on_network(DEVNET, SEPOLIA.id).unwrap_err();
    assert!(why.contains("pick Local dev chain"), "{why}");
}

#[cfg(not(feature = "dev-chain"))]
#[test]
fn a_release_wallet_never_buys_on_the_dev_chain() {
    let why = on_network(DEVNET, SEPOLIA.id).unwrap_err();
    assert!(why.contains("no market contract"), "{why}");
}

#[test]
fn no_market_call_is_made_for_a_purchase_on_another_network() {
    let names = Names { chain_id: SEPOLIA.id, listing: b"linux.x".to_vec(), release: Vec::new() };
    assert!(call(&names, &Reading::Commerce, SEPOLIA.id).is_ok());
    let why = call(&names, &Reading::Commerce, MAINNET.id).unwrap_err();
    assert!(why.contains("bought") || why.contains("buy again"), "{why}");
}

#[test]
fn a_switch_is_refused_while_a_purchase_is_read_or_can_be_bought() {
    assert_eq!(on_switch(None), Ok(false), "no purchase: the switch goes ahead");
    assert!(on_switch(Some((true, false))).is_err(), "still being read");
    assert!(on_switch(Some((false, true))).is_err(), "its terms read: buy or cancel first");
    assert!(on_switch(Some((true, true))).is_err());
    assert_eq!(on_switch(Some((false, false))), Ok(true), "one already refused is dropped");
    let why = on_switch(Some((false, true))).unwrap_err();
    assert!(why.contains("buy or cancel it, then switch"), "{why}");
}
