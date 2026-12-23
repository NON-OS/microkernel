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

//! Further accounts are looked for on their own branches first, then on the
//! old path, a path left only after twenty unused addresses in a row, a few
//! to one read, and further when the person asks. An address was used once
//! it sent a transaction or holds ETH or a token; an answer that does not
//! come whole says nothing of any of them.

use super::file::MAX_INDEX;
use super::scan::{Walk, BATCH, GAP};
use super::scan_read::{answer, request};

/// Every account looked at until the walk ends, given which were used.
fn walk(w: &mut Walk, used_at: &[(u8, bool)]) -> Vec<(u8, bool)> {
    let (mut seen, before) = (Vec::new(), usize::from(w.looked()));
    while let Some(look) = w.next() {
        assert!((1..=BATCH).contains(&look.count), "{look:?}");
        w.took(&look, look.paths().map(|p| used_at.contains(&p)));
        seen.extend(look.paths());
    }
    assert_eq!(usize::from(w.looked()), before + seen.len());
    seen
}

fn on(branched: bool, to: u8) -> Vec<(u8, bool)> {
    (1..=to).map(|i| (i, branched)).collect()
}

#[test]
fn twenty_unused_on_the_newest_path_then_twenty_on_the_old_one() {
    assert_eq!(GAP, 20);
    assert_eq!(walk(&mut Walk::default(), &[]), [on(true, 20), on(false, 20)].concat());
}

#[test]
fn money_behind_nineteen_unused_is_found_and_behind_twenty_when_asked() {
    let used = [(20, true), (40, true), (61, true)];
    let mut w = Walk::default();
    let first = walk(&mut w, &used);
    assert!(first.contains(&(40, true)), "nineteen lie between them");
    assert_eq!(first, [on(true, 60), on(false, 20)].concat());
    w.further();
    let more = walk(&mut w, &used);
    assert_eq!(more[0], (61, true), "on from where it stood");
    assert_eq!(more.len(), 21 + 20, "twenty past the one found, twenty on the old path");
}

#[test]
fn no_account_is_looked_at_twice_or_past_the_last_one() {
    let mut w = Walk::default();
    let mut seen = walk(&mut w, &[]);
    while !w.at_the_end() {
        w.further();
        seen.extend(walk(&mut w, &[]));
    }
    assert_eq!(w.next(), None);
    w.further();
    assert_eq!(w.next(), None, "nothing lies past it");
    seen.sort_unstable();
    let mut all = [on(true, MAX_INDEX), on(false, MAX_INDEX)].concat();
    all.sort_unstable();
    assert_eq!(seen, all);
}

const CHAIN: u64 = 1;

/// The answers of a node: its chain, then for each address the count of
/// sent transactions, ETH, and two tokens.
fn node(chain: &str, each: &[[&str; 4]]) -> Vec<u8> {
    let mut all = vec![format!(r#"{{"jsonrpc":"2.0","id":1,"result":"{chain}"}}"#)];
    for (i, values) in each.iter().enumerate() {
        for (j, v) in values.iter().enumerate() {
            let id = 100 + i * 10 + j;
            all.push(match v.strip_prefix('!') {
                Some(why) => {
                    format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{{"message":"{why}"}}}}"#)
                }
                None => format!(r#"{{"jsonrpc":"2.0","id":{id},"result":"{v}"}}"#),
            });
        }
    }
    format!("[{}]", all.join(",")).into_bytes()
}

#[test]
fn an_address_was_used_once_it_sent_or_holds_any_coin() {
    let each = [
        ["0x0", "0x0", "0x00", "0x0"],
        ["0x1", "0x0", "0x00", "0x0"],
        ["0x0", "0x1", "0x00", "0x0"],
        ["0x0", "0x0", "0x01", "0x0"],
        ["0x0", "0x0", "0x00", "0x9"],
        ["0x0", "0x0", "0x", "0x"],
    ];
    let said = answer(&node("0x1", &each), CHAIN, 6, 2);
    assert_eq!(said.as_deref(), Some(&[false, true, true, true, true, false][..]));
}

#[test]
fn an_answer_that_is_not_whole_says_nothing() {
    let good = ["0x0", "0x0", "0x0", "0x0"];
    assert_eq!(answer(&node("0x1", &[good]), CHAIN, 1, 2), Some(vec![false]));
    for at in 0..4 {
        let mut bad = good;
        bad[at] = "!busy";
        assert_eq!(answer(&node("0x1", &[good, bad]), CHAIN, 2, 2), None, "answer {at}");
    }
    assert_eq!(answer(&node("0x1", &[["0x0", "0x", "0x0", "0x0"]]), CHAIN, 1, 2), None, "no ETH");
    assert_eq!(answer(&node("0x1", &[good]), CHAIN, 2, 2), None, "one is missing");
    assert_eq!(answer(&node("0x2", &[good]), CHAIN, 1, 2), None, "another network");
    assert_eq!(answer(b"", CHAIN, 1, 2), None);
}

#[test]
fn one_batch_asks_all_of_it() {
    let (a, tokens) = ([[0xA1; 20], [0xB2; 20]], [[0x70; 20], [0x71; 20]]);
    let body = String::from_utf8(request(&a, &tokens)).expect("text");
    let count = |what: &str| body.matches(what).count();
    assert_eq!(count("eth_chainId"), 1);
    for (method, n) in [("eth_getTransactionCount", 2), ("eth_getBalance", 2), ("eth_call", 4)] {
        assert_eq!(count(method), n, "{method}");
    }
    for a in ["a1", "b2"] {
        assert_eq!(count(&a.repeat(20)), 4, "each of the four asks names it");
    }
    let ids = [100, 101, 102, 103, 110, 111, 112, 113];
    assert!(ids.iter().all(|id| count(&format!("\"id\":{id}}}")) == 1), "{body}");
}
