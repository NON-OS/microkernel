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
//! The reading of the pool account: every held line whole or the reading
//! refused, ETH and a token side by side, and a pool counted as staked only
//! when the stake was read and is above zero.

use crate::shield::pool_view::{
    address, bundlers_serve, too_much, view_from, Holding, NO_VIEW, ONE_PAYMENT, TOO_MUCH,
};

const ETH: &str = "0x0000000000000000000000000000000000000000";
const NOX: &str = "0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca";

fn body(extra: &str) -> String {
    format!("open=1\nchain=1\npool={NOX}\naddress=nox1a\nread_to=26608700\ntransfers=8\nwaiting=2\n{extra}")
}

#[test]
fn a_synced_account_names_each_asset_and_the_stake() {
    let held = format!("held={ETH}|5000|1200|3|1000000000000|4000\nheld={NOX}|70|0|1||70\nstake=0");
    let v = view_from(&body(&held)).expect("a view");
    assert_eq!((v.read_to, v.waiting, v.stake), (Some(26_608_700), 2, Some(0)));
    let eth = Holding {
        asset: [0; 20],
        spendable: 5000,
        pending: 1200,
        notes: 3,
        unit: Some(1_000_000_000_000),
        one: 4000,
    };
    assert_eq!(v.held[0], eth);
    assert_eq!((v.held[1].asset, v.held[1].unit), (address(NOX).expect("an address"), None));
    assert!(!bundlers_serve(&v));
}

#[test]
fn only_a_stake_that_was_read_and_is_above_zero_opens_the_bundlers() {
    let unread = view_from(&body("")).expect("a view");
    assert_eq!((unread.stake, bundlers_serve(&unread)), (None, false));
    let staked = view_from(&body("stake=1000000000000000000")).expect("a view");
    assert!(bundlers_serve(&staked));
}

#[test]
fn an_account_opened_and_not_yet_read_holds_nothing() {
    let v = view_from(&format!("open=1\nchain=1\npool={NOX}\naddress=nox1a")).expect("a view");
    assert_eq!((v.read_to, v.waiting, v.stake, v.held.len()), (None, 0, None, 0));
}

#[test]
fn a_closed_account_or_a_garbled_line_is_refused_whole() {
    let refused = |b: &str| assert_eq!(view_from(b), Err(NO_VIEW));
    refused("open=0");
    refused("");
    refused(&body(&format!("held={ETH}|5000|1200|3|1000")));
    refused(&body(&format!("held={ETH}|5000|1200|3|1000|9|9")));
    refused(&body(&format!("held={ETH}|-1|0|1|1000|0")));
    refused(&body(&format!("held={ETH}|1|0|1|0|1")));
    refused(&body(&format!("held={}|1|0|1|1000|1", &ETH[..41])));
    refused(&body(&format!("held={ETH}|1|0|1|1000|1\nheld=junk")));
    refused(&body("stake=lots"));
    refused(&body("").replace("waiting=2", "waiting=two"));
    refused(&body("").replace("read_to=26608700", "read_to=99999999999999999999"));
}

#[test]
fn more_than_one_payment_spends_is_named_before_the_proof() {
    assert_eq!(too_much(None, 9), None, "unread: the shield decides");
    assert_eq!(too_much(Some((10, 6)), 11), Some(TOO_MUCH));
    assert_eq!(too_much(Some((10, 6)), 7), Some(ONE_PAYMENT));
    assert_eq!(too_much(Some((10, 6)), 6), None);
    let v = view_from(&body(&format!("held={ETH}|10|0|3|1000|6"))).expect("a view");
    assert_eq!((v.held[0].spendable, v.held[0].one), (10, 6));
    refused_one(&format!("held={ETH}|10|0|3|1000|x"));
    let form = include_str!("../../capsule_wallet_nonos/src/wallet/shield/pool_spend.rs");
    assert!(form.contains("match too_much(spendable(state, &asset), asked.0 .0) {"), "asked");
}

fn refused_one(line: &str) {
    assert_eq!(view_from(&body(line)), Err(NO_VIEW));
}
