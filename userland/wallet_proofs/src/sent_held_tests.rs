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

//! What waiting payments hold back, what is trimmed, and a broadcast that broke off.

use super::*;

#[test]
fn waiting_payments_hold_back_what_they_may_spend() {
    let mut l = Ledger::default();
    l.record(sent(MAINNET, 4, 1));
    l.record(sent(MAINNET, 5, 2));
    assert_eq!(l.held(MAINNET, &ME, NOX), (200, 10));
    assert_eq!(l.held(MAINNET, &ME, ETH), (200, 0));
    l.judge(&[1; 32], reading(Some((100, true)), 100, 5, 6), 2_000);
    assert_eq!(l.held(MAINNET, &ME, NOX), (100, 5), "one in a block is in the balance");
    assert_eq!(l.held(SEPOLIA, &ME, NOX), (0, 0));
}

#[test]
fn settled_payments_are_trimmed_and_waiting_ones_never() {
    let mut l = Ledger::default();
    l.record(sent(MAINNET, 0, 200));
    for i in 1..=100u8 {
        let mut s = sent(MAINNET, u64::from(i), i);
        s.fate = Fate::Confirmed { ok: true };
        l.record(s);
    }
    assert_eq!((l.list.len(), l.dropped), (SENT_MAX, 5));
    assert!(l.get(&[200; 32]).is_some(), "the waiting one is kept");
    assert!(l.get(&[5; 32]).is_none() && l.get(&[6; 32]).is_some(), "the oldest went");
}

#[test]
fn a_broadcast_that_broke_off_holds_the_next_until_settled() {
    let mut l = Ledger::default();
    let mut s = sent(MAINNET, 4, 1);
    s.word = Word::Unknown;
    l.record(s);
    assert!(l.unsure_waiting(MAINNET, &ME));
    /* Kept across a switch: back on mainnet it still holds. */
    assert!(!l.unsure_waiting(SEPOLIA, &ME));
    /* Late and unseen it may still be in a node: it holds until settled. */
    assert_eq!(l.judge(&[1; 32], reading(None, 100, 4, 5), 1_000 + 600_000), None);
    assert!(l.unsure_waiting(MAINNET, &ME), "no time alone releases it");
    l.judge(&[1; 32], reading(Some((100, true)), 100, 5, 5), 2_000);
    assert!(!l.unsure_waiting(MAINNET, &ME), "in a block, it landed");
    /* Two hosts, late, see no block and no node with it: it never went. */
    let mut gone = Ledger::default();
    gone.record(Sent { word: Word::Unknown, ..sent(MAINNET, 4, 1) });
    let late = 1_000 + DROP_MS;
    gone.judge(&[1; 32], reading(None, 100, 4, 4), late);
    gone.judge(&[1; 32], second(reading(None, 100, 4, 4)), late);
    assert!(!gone.unsure_waiting(MAINNET, &ME), "dropped, its nonce is free");
    assert_eq!(gone.next_nonce(MAINNET, &ME, 4), Some(4), "no gap behind it");
    /* A sent one that the node took does not hold a payment here. */
    let mut taken = Ledger::default();
    taken.record(sent(MAINNET, 4, 1));
    assert!(!taken.unsure_waiting(MAINNET, &ME));
    /* Every new signature of the account is held by it (send/confirm_hold.rs). */
    let hold = include_str!("../../capsule_wallet_nonos/src/wallet/send/confirm_hold.rs");
    assert!(hold.contains("    if state.broadcast.sent.unsure_waiting(chain, me) {"));
}
