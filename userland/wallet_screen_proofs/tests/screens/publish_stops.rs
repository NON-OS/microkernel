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

//! A publisher's transaction stopped at each point between its signature
//! and settle's answer: its row is written before settle is given the
//! bytes, and the next start asks the chain about it.

use nonos_settle_proto::Quote;
use wallet_screen_proofs::wallet::history::file::{body, opened, sealed, Rows};
use wallet_screen_proofs::wallet::history::UNWRITTEN;
use wallet_screen_proofs::wallet::intent::IntentStep;
use wallet_screen_proofs::wallet::publish::send_answer::answered;
use wallet_screen_proofs::wallet::publish::send_sign::taken;
use wallet_screen_proofs::wallet::publish::sending::Asked;
use wallet_screen_proofs::wallet::screen::side::activity_rows::{fate, what};
use wallet_screen_proofs::wallet::send::sent::Ledger;
use wallet_screen_proofs::wallet::state::State;

use crate::armed_states::bond;

const HASH: [u8; 32] = [0xAB; 32];
const KEY: [u8; 32] = [3; 32];

fn step(s: &State) -> IntentStep {
    s.publisher.sending.as_ref().expect("under way").step
}

fn quote(s: &State) -> Quote {
    match step(s) {
        IntentStep::Review { quote } => quote,
        _ => panic!("not under review"),
    }
}

/// The bond signed; `saved` says whether a disk must take its row.
fn signed(saved: bool) -> State {
    let mut s = bond();
    s.vault.saved = saved;
    let q = quote(&s);
    taken(&mut s, Ok((vec![2, 9], q, HASH)));
    s
}

fn line(l: &Ledger) -> String {
    l.get(&HASH).map(fate).unwrap_or_default()
}

/// The ledger after the power went and the wallet started again, the disk
/// holding what the rows were when it went.
fn next(s: &State) -> Ledger {
    let (l, me) = (&s.broadcast.sent, s.acct.address);
    let sent = l.list.iter().map(|r| (*r, l.publisher.contains(&r.hash))).collect();
    let file = sealed(&KEY, &[1; 12], &me, &body(&Rows { sent, ..Rows::default() }, 1));
    let (_, rows) = opened(&KEY, &me, &file, 0).expect("this wallet's");
    let mut l = Ledger::default();
    l.restore(rows.sent, 0, 1_800_000_000);
    l
}

#[test]
fn nothing_signed_leaves_no_row() {
    let mut s = bond();
    taken(&mut s, Err("the keyring would not sign this transaction"));
    assert!(matches!(step(&s), IntentStep::Failed(_)) && s.broadcast.sent.list.is_empty());
}

#[test]
fn a_stop_after_the_row_is_written_is_asked_about_at_the_next_start() {
    let s = signed(false);
    assert_eq!(step(&s), IntentStep::Broadcasting, "settle is given the bytes only now");
    assert_eq!(line(&s.broadcast.sent), "Sending");
    let l = next(&s);
    assert_eq!(line(&l), "Not known yet");
    assert_eq!(l.get(&HASH).map(|r| what(&r.did)).as_deref(), Some("Publisher call"));
    assert_eq!(l.open(1, &s.acct.address), [HASH]);
    assert!(l.publisher.contains(&HASH) && l.waiting_of(1, &s.acct.address, true));
    assert_eq!(l.next_nonce(1, &s.acct.address, 4), Some(5), "its nonce is held meanwhile");
}

#[test]
fn settle_s_answer_or_none_is_what_the_row_says() {
    let mut s = signed(false);
    answered(&mut s, Asked::Broadcast, Ok(HASH.to_vec()), 1);
    assert_eq!(line(&s.broadcast.sent), "Sent, not in a block yet");
    assert_eq!(line(&next(&s)), "Sent, not in a block yet");
    let mut s = signed(false);
    answered(&mut s, Asked::Broadcast, Err(-110), 1);
    assert!(matches!(step(&s), IntentStep::Unsure { .. }));
    assert_eq!(line(&s.broadcast.sent), "Not known yet");
    assert_eq!(line(&next(&s)), "Not known yet");
}

#[test]
fn no_row_no_broadcast_until_the_person_was_told() {
    let mut s = signed(true);
    assert!(matches!(step(&s), IntentStep::Review { .. }), "the review stands again");
    let raw = |s: &State| s.publisher.sending.as_ref().is_some_and(|p| p.raw.is_some());
    assert!(!raw(&s) && s.broadcast.sent.list.is_empty() && s.failure == Some(UNWRITTEN));
    let q = quote(&s);
    taken(&mut s, Ok((vec![2, 9], q, HASH)));
    assert!(raw(&s) && step(&s) == IntentStep::Broadcasting);
    assert_eq!(line(&s.broadcast.sent), "Sending");
}
