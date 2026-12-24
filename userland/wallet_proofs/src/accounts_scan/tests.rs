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

//! A phrase restored from words is looked for at indices 1 to 7 on both
//! paths, in index order, a path left after two unused addresses in a row,
//! never past the room of the list; an address counts as used once it sent
//! a transaction or holds anything, and as unread when its count was not
//! read. The wiring is read from the source.

use super::scan::{next, plan, used, Probe, GAP};

const RUN: &str = include_str!("../../../capsule_wallet_nonos/src/wallet/accounts/scan_run.rs");
const ADD: &str = include_str!("../../../capsule_wallet_nonos/src/wallet/accounts/add.rs");
const RECOVER: &str =
    include_str!("../../../capsule_wallet_nonos/src/wallet/event/custody/recover_keyring.rs");
const FINISH: &str =
    include_str!("../../../capsule_wallet_nonos/src/wallet/event/probe/probe_finish.rs");

fn p(index: u8, branched: bool, used: bool) -> Probe {
    Probe { index, branched, used }
}

/// Every address the planner asks for, given which ones were used.
fn walk(used_at: &[(u8, bool)], room: usize) -> Vec<(u8, bool)> {
    let mut seen = Vec::new();
    while let Some((i, b)) = next(&seen, room) {
        seen.push(p(i, b, used_at.contains(&(i, b))));
    }
    seen.iter().map(|s| (s.index, s.branched)).collect()
}

#[test]
fn a_fresh_phrase_looks_at_two_of_each_path_and_stops() {
    assert_eq!(GAP, 2);
    assert_eq!(walk(&[], 7), [(1, false), (1, true), (2, false), (2, true)]);
}

#[test]
fn a_used_address_keeps_its_path_going_and_the_other_stops_on_its_own() {
    let asked = walk(&[(1, false), (3, false)], 7);
    assert_eq!(
        asked,
        [(1, false), (1, true), (2, false), (2, true), (3, false), (4, false), (5, false)]
    );
    let asked = walk(&[(2, true)], 7);
    assert!(
        asked.contains(&(3, true)) && asked.contains(&(4, true)) && !asked.contains(&(5, true))
    );
    assert!(!asked.contains(&(3, false)), "the old path stopped after 1 and 2");
}

#[test]
fn the_scan_never_finds_more_than_the_list_holds() {
    let all: Vec<(u8, bool)> = (1..=7).flat_map(|i| [(i, false), (i, true)]).collect();
    let asked = walk(&all, 3);
    assert_eq!(asked.len(), 3);
    assert_eq!(next(&[], 0), None);
    assert_eq!(walk(&all, 99).len(), 14, "indices 1 to 7 on both paths and no more");
}

/// The scan as the wallet runs it: the list grows as accounts are found, and
/// `added` joins it by hand after the first look.
fn run(used_at: &[(u8, bool)], added: Option<(u8, bool)>) -> Vec<(u8, bool)> {
    let (mut seen, mut held) = (Vec::new(), vec![(0, false)]);
    while let Some((i, b)) = plan(&mut seen, &held, 8 - held.len()) {
        let used = used_at.contains(&(i, b));
        seen.push(p(i, b, used));
        if used {
            held.push((i, b));
        }
        if seen.len() == 1 {
            held.extend(added);
        }
    }
    held
}

#[test]
fn the_scan_fills_the_whole_list_as_it_grows() {
    let old: Vec<(u8, bool)> = (1..=7).map(|i| (i, false)).collect();
    assert_eq!(run(&old, None)[1..], old, "seven further accounts on the old path");
    let all: Vec<(u8, bool)> = (1..=7).flat_map(|i| [(i, false), (i, true)]).collect();
    assert_eq!(run(&all, None).len(), 8, "eight accounts and no more");
}

#[test]
fn an_account_added_during_the_scan_is_listed_once() {
    let held = run(&[(1, true), (2, true)], Some((1, true)));
    assert_eq!(held, [(0, false), (1, true), (2, true)]);
    assert!(ADD.contains("super::scan_run::step_back(state);"));
}

#[test]
fn an_address_is_used_once_it_sent_or_holds_anything() {
    let some = |b: u8| {
        let mut v = [0u8; 32];
        v[31] = b;
        Some(v)
    };
    assert_eq!(used(Some(0), &[some(0), None]), Some(false));
    assert_eq!(used(Some(3), &[some(0)]), Some(true));
    assert_eq!(used(Some(0), &[None, some(1)]), Some(true));
    assert_eq!(used(None, &[some(1)]), None, "unread is never taken for unused");
}

#[test]
fn the_scan_starts_after_a_restore_keeps_what_was_used_and_frees_the_rest() {
    assert!(RECOVER.contains("crate::wallet::accounts::begin_scan(state);"));
    assert!(FINISH.contains("let read = snap.as_deref().filter(|_| here);"));
    assert!(FINISH.contains("if crate::wallet::accounts::scan_took(state, &address, read) {"));
    assert!(RUN.contains("Some(true) if listed => {\n            state.acct.list.push(at);\n            let _ = super::save(state);"));
    /* The settle account is never listed on the Ethereum side. */
    assert!(RUN.contains("let listed = !crate::wallet::send::sender::is_settle_path("));
    assert!(RUN.contains("let _ = forget_key(port, owner, at.id);"));
    assert!(RUN.contains("super::reset_root(state);"), "account 0 first");
    assert!(RUN.contains("state.status = UNCHECKED;"), "a read that did not come is said");
}
