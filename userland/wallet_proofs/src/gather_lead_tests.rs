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

//! Bytes ahead of an answer that hold none of it, a TLS 1.3 server's
//! session tickets, do not begin the quiet wait: the answer of a slow node
//! is waited for under the first wait, from the request, and tickets alone
//! are no answer. The exchange holds as not yet what opens to no
//! application data, once each record of it is whole.

use super::gather_rig::{never, BOUNDS};
use crate::wallet::net::step::gather::{Gather, Gathered};

#[test]
fn an_answer_behind_the_tickets_is_waited_for_under_the_first_wait() {
    let mut g = Gather::new(BOUNDS, 0);
    assert_eq!(g.take(b"tk", false, 10, never), Gathered::More);
    g.not_yet();
    assert_eq!(g.take(b"", false, 10 + 200, never), Gathered::More, "no quiet wait yet");
    assert_eq!(g.take(b"", false, 999, never), Gathered::More);
    assert_eq!(g.take(b"answer", false, 999, never), Gathered::More);
    assert_eq!(g.take(b"", false, 999 + 199, never), Gathered::More);
    assert_eq!(g.take(b"", false, 999 + 200, never), Gathered::Whole(b"tkanswer".to_vec()));
}

#[test]
fn tickets_alone_are_no_answer_by_the_first_wait_or_the_end() {
    let mut g = Gather::new(BOUNDS, 0);
    assert_eq!(g.take(b"tk", false, 10, never), Gathered::More);
    g.not_yet();
    assert_eq!(g.take(b"", false, 999, never), Gathered::More);
    assert_eq!(
        g.take(b"", false, 1_000, never),
        Gathered::Nothing,
        "from the request, not the tickets"
    );
    let mut ended = Gather::new(BOUNDS, 0);
    assert_eq!(ended.take(b"tk", false, 10, never), Gathered::More);
    ended.not_yet();
    assert_eq!(ended.take(b"", true, 20, never), Gathered::Nothing);
    assert_eq!(ended.so_far(), b"", "taken with the judgement");
}

#[test]
fn a_gather_told_nothing_keeps_its_quiet_wait() {
    let mut g = Gather::new(BOUNDS, 0);
    assert_eq!(g.take(b"tk", false, 10, never), Gathered::More);
    assert_eq!(g.so_far(), b"tk");
    assert_eq!(g.take(b"", false, 210, never), Gathered::Whole(b"tk".to_vec()));
}

fn answer_code() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("../capsule_wallet_nonos/src/wallet/net/step/exchange/answer.rs");
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn the_exchange_holds_what_opens_to_no_answer_as_not_yet() {
    let code = answer_code();
    let more = code.find("Gathered::More => {").expect("a slice with more to come");
    let held = code.find("self.hold_for_answer();").expect("held");
    assert!(more < held && held < code.find("Gathered::Nothing").unwrap(), "on each slice");
    let body = &code[code.find("fn hold_for_answer").expect("its reader")..];
    let began = body.find("!reader.plaintext().is_empty()").expect("began on a byte of it");
    let whole = body.find("records_whole(&wire)").expect("each record whole");
    let not_yet = body.find("gather.not_yet();").expect("held as not yet");
    assert!(began < whole && whole < not_yet, "only records whole and empty are not yet");
    assert!(body.find("if self.answer_began").unwrap() < began, "once begun, never again");
}
