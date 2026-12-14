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

//! A read is the answer of one host held to that of another host than it;
//! a read no second host answers is refused, never taken alone.

use std::collections::BTreeMap;

use nonos_eth_rpc::request_chain_id;

use super::super::pool_agree::SPLIT;
use super::{checked, ALONE};

const HOSTS: [&str; 3] = ["a", "b", "c"];
const ONE: &str = r#"{"jsonrpc":"2.0","id":1,"result":"0x1"}"#;
const FIVE: &str = r#"{"jsonrpc":"2.0","id":1,"result":"0x5"}"#;
const NO: &str = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32600}}"#;

/// Asks `HOSTS` from `at`, each answering as `said` names (a missing host
/// is down); the hosts asked, in order, and the answer.
fn ask(said: &[(&str, &str)], at: &mut usize) -> (Vec<String>, Result<Vec<u8>, String>) {
    let said: BTreeMap<&str, &str> = said.iter().copied().collect();
    let mut asked = Vec::new();
    let mut post = |host: &str| {
        asked.push(String::from(host));
        said.get(host).map(|r| r.as_bytes().to_vec()).ok_or_else(|| String::from("down"))
    };
    let answer = checked(&HOSTS, at, &request_chain_id(1), &mut post);
    (asked, answer)
}

#[test]
fn two_hosts_that_agree_answer_and_the_second_is_another_host() {
    let mut at = 1;
    let (asked, answer) = ask(&[("a", ONE), ("b", ONE), ("c", ONE)], &mut at);
    assert_eq!(answer, Ok(ONE.as_bytes().to_vec()));
    assert_eq!((asked, at), (vec![String::from("b"), String::from("c")], 1));
    // The first down: the next answers, and the second is past it.
    let (asked, answer) = ask(&[("a", ONE), ("c", ONE)], &mut at);
    assert_eq!(answer, Ok(ONE.as_bytes().to_vec()));
    assert_eq!((asked, at), (vec![String::from("b"), String::from("c"), String::from("a")], 2));
}

#[test]
fn hosts_that_disagree_are_refused() {
    let (_, answer) = ask(&[("a", ONE), ("b", FIVE), ("c", ONE)], &mut 0);
    assert_eq!(answer, Err(String::from(SPLIT)));
}

#[test]
fn one_host_alone_is_never_taken() {
    for said in [&[("a", ONE)][..], &[("a", ONE), ("b", NO), ("c", NO)]] {
        let (asked, answer) = ask(said, &mut 0);
        assert_eq!(answer, Err(String::from(ALONE)), "{said:?}");
        assert_eq!(asked.len(), 3, "every other host was asked");
    }
    let mut post = |_: &str| Ok(ONE.as_bytes().to_vec());
    let lone = checked(&["a"], &mut 0, &request_chain_id(1), &mut post);
    assert_eq!(lone, Err(String::from(ALONE)), "one host is no check");
}

#[test]
fn a_refusal_of_every_host_is_answered_as_it_came_and_carries_nothing() {
    let (asked, answer) = ask(&[("a", NO), ("b", NO), ("c", NO)], &mut 0);
    assert_eq!(answer, Ok(NO.as_bytes().to_vec()));
    assert_eq!(asked.len(), 3);
    let (_, answer) = ask(&[], &mut 0);
    assert_eq!(answer, Err(String::from("c: down")));
}
