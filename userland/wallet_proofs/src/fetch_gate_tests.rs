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

//! The account refresh holds the token to its pin: the batch asks for the
//! proxy slot and the implementation code, and a NOX balance is taken only
//! from a reply that shows the pinned code.

use super::*;

#[test]
fn mainnet_refresh_asks_the_token_code() {
    let _held = hold();
    chain::pick(false);
    let text = String::from_utf8(snapshot_request(&ADDR, chain::current())).unwrap();
    assert!(text.contains("eth_getStorageAt") && text.contains("eth_getCode"));
    for id in [ID_CODE, ID_SLOT, ID_VERSION, 10] {
        assert_eq!(text.matches(&format!(r#""id":{id}}}"#)).count(), 1);
    }
    assert!(text.contains(&hex(&NOX_FINAL_IMPLEMENTATION)[2..]));
}

#[test]
fn another_token_code_shows_no_nox_balance() {
    let _held = hold();
    chain::pick(false);
    let mut code = final_like(&NOX_FINAL_IMPLEMENTATION);
    code[9] ^= 1;
    let mut parts = common();
    let mut evidence = gate_answers();
    let pinned = format!(r#""id":{ID_CODE},"#);
    let response = evidence.iter_mut().find(|line| line.contains(&pinned)).unwrap();
    *response = quantity(ID_CODE, &hex(&code)[2..]);
    parts.extend(evidence);
    let s = parse_snapshot(&reply(&parts), chain::current(), kec);
    assert_eq!(s.nox_balance, None);
    assert!(s.nox_unrecognised);
    assert_eq!(s.eth_balance, Some(q(ETH)));
}

#[test]
fn no_gate_answer_shows_no_nox_balance() {
    let _held = hold();
    chain::pick(false);
    let s = parse_snapshot(&reply(&common()), chain::current(), kec);
    assert_eq!(s.nox_balance, None);
    assert!(s.nox_unrecognised);
}

#[test]
fn the_pinned_code_shows_the_balance() {
    let _held = hold();
    chain::pick(false);
    let mut parts = common();
    parts.extend(gate_answers());
    let s = parse_snapshot(&reply(&parts), chain::current(), kec);
    assert_eq!(s.nox_balance, Some(q(NOX)));
    assert!(!s.nox_unrecognised);
}

#[test]
fn sepolia_is_unread_and_asks_no_code() {
    let _held = hold();
    chain::pick(true);
    let text = String::from_utf8(snapshot_request(&ADDR, chain::current())).unwrap();
    assert!(!text.contains("eth_getCode"));
    let s = parse_snapshot(&reply(&common()), chain::current(), kec);
    assert_eq!(s.nox_balance, None);
    assert!(s.nox_unrecognised);
}

#[test]
fn the_answer_is_bound_to_the_network_that_requested_it() {
    let _held = hold();
    chain::pick(false);
    let requested = chain::current();
    let mut parts = common();
    parts.extend(gate_answers());
    chain::pick(true);
    let response = reply(&parts);
    assert_eq!(parse_snapshot(&response, requested, kec).nox_balance, Some(q(NOX)));
    assert!(parse_snapshot(&response, chain::current(), kec).nox_unrecognised);
}
