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

//! What a deposit and a spend answer and refuse, with no chain to ask.

use shield_wire::{field, fields};

use super::super::pool_calls::pool_call;
use super::super::pool_deposit::made;
use super::super::pool_session::{with, GATE};
use super::super::{lock, pool_open};
use super::{pool_spend, NOTHING_HELD};

const WORDS: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
const POOL: &str = "0xafd32f7b0e40844257853473602f8cb6570e21e2";
const ETH: &str = "0x0000000000000000000000000000000000000000";
const SENDER: &str = "0x5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";

#[test]
fn a_deposit_names_its_calls_and_a_spend_is_refused_without_notes_or_an_account() {
    let _gate = GATE.lock().unwrap_or_else(|e| e.into_inner());
    assert!(pool_spend(&["insert", ETH, SENDER]).is_err());
    pool_open(&["1", POOL, "100", WORDS]).expect("opens");

    // ETH: one call, exactly 5 units as its value.
    let unit = 1_000_000_000_000u128;
    let eth = with(|s| made(s, &[0; 20], 5, unit)).expect("a deposit");
    let cost = field(eth.text(), "cost").expect("cost").to_string();
    assert_eq!(cost, "5000000000000");
    assert_eq!(field(eth.text(), "fee"), None);
    let calls: Vec<&str> = fields(eth.text(), "call").collect();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].starts_with(&format!("{POOL}|{cost}|")));
    assert_eq!(field(pool_call(&["0", "0"]).expect("a piece").text(), "left"), Some("0"));

    // A token: the approval of exactly the cost, then the payment, no value.
    let token = with(|s| made(s, &[0xa0; 20], 5, 1_000)).expect("a deposit");
    let calls: Vec<&str> = fields(token.text(), "call").collect();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], format!("0x{}|0|68", "a0".repeat(20)));
    assert!(calls[1].starts_with(&format!("{POOL}|0|")));
    let approve = pool_call(&["0", "0"]).expect("a piece");
    let data = field(approve.text(), "data").expect("data");
    assert!(data.starts_with("0x095ea7b3") && data.ends_with(&format!("{:x}", 5_000u32)));

    for bad in [
        &["send", ETH, "1", "nox1notanaddress", SENDER][..],
        &["send", ETH, "0", "nox1", SENDER],
        &["withdraw", ETH, "1", "0x77", SENDER],
        &["operation", ETH, "1", SENDER, SENDER, "0", "0"],
        &["operation", ETH, "1", SENDER, SENDER, "5", "6"],
        &["insert", "eth", SENDER],
        &["burn", ETH, "1"],
    ] {
        assert!(pool_spend(bad).is_err(), "{bad:?}");
    }
    // Nothing is read: no note to spend, and no node is asked.
    let Err(why) = pool_spend(&["withdraw", ETH, "1", SENDER, SENDER]) else { panic!() };
    assert_eq!(why, NOTHING_HELD);
    // The gasless path is on: the pool binds the gas of the operation to
    // its proof, so it too stops only for want of a note.
    let operation = ["operation", ETH, "1", SENDER, SENDER, "50000000000", "1000000000"];
    let Err(why) = pool_spend(&operation) else { panic!() };
    assert_eq!(why, NOTHING_HELD);

    lock().expect("locks");
    assert!(pool_call(&["0", "0"]).is_err());
    assert!(pool_spend(&["insert", ETH, SENDER]).is_err());
}

/// An insert says which of this account's payments it puts in the tree
/// and which it leaves waiting (Session::inserts_own), for the wallet to
/// say no more than that.
#[test]
fn an_insert_tells_what_it_does_for_this_account() {
    let job = include_str!("pool_spend.rs");
    let at = job.find("if f.first() == Some(&\"insert\") {").expect("asked for an insert");
    let put = job.find(".put(\"mine\", &own.0.to_string()).put(\"left\", &own.1.to_string());");
    assert!(put.is_some_and(|p| p > at), "said for an insert");
    assert!(job.contains("let own = session.inserts_own();"), "from the session");
}
