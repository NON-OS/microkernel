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

//! The review of a private payment or a withdrawal names, before anything
//! is signed, the amount and its receiver, the account that signs, the pool
//! contract, the gas limit and the most that account can pay.

use crate::exact::exact_text;
use crate::shield::pool_facts::{asset_of, facts, short, Asked, Spend};

const NOX1: &str = "nox1qqqqqqqqq0123456789abcdefghijklmnopqrstuvwxyzui4crrow";

fn asked(spend: Spend, to: &str) -> Asked<'_> {
    Asked {
        spend,
        amount: "0.003 ETH",
        to,
        from: "0x20F3000000000000000000000000000000B1A1",
        contract: "0xaFd32F7b0E40844257853473602F8Cb6570E21E2",
        gas: 1_200_000,
        value_wei: 0,
        fee_cap_wei: 702_000_000_000_000,
    }
}

fn eth(wei: u128) -> String {
    exact_text(wei, 18)
}

#[test]
fn a_private_payment_names_amount_receiver_from_gas_and_the_most_it_costs() {
    let rows = facts(&asked(Spend::Pay, NOX1), eth);
    let labels: Vec<&str> = rows.iter().map(|r| r.0).collect();
    assert_eq!(
        labels,
        [
            "pays privately",
            "to",
            "from",
            "contract",
            "gas limit",
            "network fee, at most",
            "this account pays, at most"
        ]
    );
    assert_eq!(rows[0].1, "0.003 ETH");
    assert_eq!(rows[1].1, "nox1qqqqq…ui4crrow");
    assert_eq!(rows[2].1, "0x20F3000000000000000000000000000000B1A1");
    assert_eq!(rows[4].1, "1200000");
    assert_eq!(rows[5].1, "0.000702 ETH");
    assert_eq!(rows[6].1, "0.000702 ETH");
}

#[test]
fn a_withdrawal_names_the_whole_account_and_adds_any_value_to_the_fee() {
    let mut a = asked(Spend::Withdraw, "0x8C1e00000000000000000000000000000044Da");
    a.value_wei = 1_000;
    let rows = facts(&a, eth);
    assert_eq!(rows[0], ("withdraws", String::from("0.003 ETH")));
    assert_eq!(rows[1].1, "0x8C1e00000000000000000000000000000044Da", "never cut");
    assert_eq!(rows[6].1, "0.000702000000001 ETH");
}

#[test]
fn a_short_address_is_shown_whole() {
    assert_eq!(short("nox1abc"), "nox1abc");
    assert_eq!(short(NOX1).chars().count(), 9 + 1 + 8);
}

#[test]
fn the_amount_is_named_in_the_asset_it_was_asked_in() {
    let all = [(0, [0; 20]), (1, [0x11; 20]), (2, [0x22; 20])];
    assert_eq!(asset_of(&[0x11; 20], &all), Some(1));
    assert_eq!(asset_of(&[0; 20], &all), Some(0));
    assert_eq!(asset_of(&[0x33; 20], &all), None);
    // The review and the plan read the flow, not the pick on the form.
    let review =
        include_str!("../../capsule_wallet_nonos/src/wallet/screen/side/review_private.rs");
    let call = include_str!("../../capsule_wallet_nonos/src/wallet/shield/pool_call.rs");
    assert!(
        review.contains("let asset = flow_asset(state);") && !review.contains("shield_ui.asset")
    );
    assert!(call.contains("(flow_asset(state), if paid"));
}
