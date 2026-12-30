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

//! On a network of the depth 26 pool the shield service is looked for, as
//! for the older pool, so the Private side is not said to have no service
//! when one runs: every way the wallet opens the shield, and its retry, ask
//! on the pool's networks too, and the account is opened in the pool once
//! the service answers. The calls go to the kernel, so the code is held by
//! its text.

const OPEN_ASK: &str = include_str!("../../capsule_wallet_nonos/src/wallet/shield/open_ensure.rs");
const RETRY: &str = include_str!("../../capsule_wallet_nonos/src/wallet/shield/open_retry.rs");
const NAV: &str = include_str!("../../capsule_wallet_nonos/src/wallet/screen/shield/nav.rs");
const ABSENT: &str =
    include_str!("../../capsule_wallet_nonos/src/wallet/screen/side/home_absent.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("{head} is not there"));
    let rest = &src[at..];
    &rest[..rest.find("\n}\n").map_or(rest.len(), |n| n + 3)]
}

#[test]
fn every_open_on_a_pool_network_looks_for_the_service_first() {
    let asked = body(OPEN_ASK, "pub fn ensure(");
    let pool = asked
        .find("if !here() && super::super::pool_open::there() {")
        .expect("the pool's networks");
    let older = asked.find("probe_then_open(state);").expect("the older pool");
    assert!(pool < older, "asked before the older pool's gate returns");
    assert!(asked.contains("return probe_then_pool(state);"));
}

#[test]
fn the_pool_is_opened_only_once_the_service_answers_and_looked_for_again_if_not() {
    let then = body(OPEN_ASK, "pub(super) fn probe_then_pool(");
    let probe = then.find("state.shield = super::super::probe::probe();").expect("looked for");
    let open = then.find("super::super::pool_open::ensure(state);").expect("opened");
    let again = then.find("later(state);").expect("looked for again");
    assert!(probe < open && open < again);
    assert!(then.contains("if state.shield.available() {"));
    assert!(
        then.contains("if state.shield_ui.pool_open || state.shield_ui.waiting.is_some() || retrying(state) {"),
        "not asked twice"
    );
}

#[test]
fn a_retry_due_on_a_pool_network_asks_again_for_the_pool() {
    let due = body(RETRY, "pub fn retry_due(");
    assert!(
        due.contains("} else if super::super::pool_open::there() && state.acct.address_ready {")
    );
    assert!(due.contains("probe_then_pool(state);"));
}

#[test]
fn the_shield_screen_looks_for_the_service_on_a_pool_network() {
    let open = body(NAV, "pub fn open(");
    assert!(open.contains(
        "if crate::wallet::shield::open::here() || crate::wallet::shield::pool_open::there() {"
    ));
    // The Private side's sentence of no service is the one it reads.
    assert!(ABSENT.contains("if !state.shield.available() {"));
}
