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

//! A payment is said to never land, dropped or replaced, only once a
//! second host says the same: one hostile node that answers no receipt,
//! or a nonce moved, cannot free its nonce or call it gone alone.

use super::*;

#[test]
fn one_host_alone_never_says_a_payment_is_dropped() {
    let mut l = Ledger::default();
    l.record(sent(MAINNET, 4, 1));
    let late = 1_000 + DROP_MS;
    for _ in 0..4 {
        assert_eq!(l.judge(&[1; 32], reading(None, 100, 4, 4), late), None);
    }
    assert_eq!(l.get(&[1; 32]).map(|s| s.fate), Some(Fate::Waiting));
    assert_eq!(l.next_nonce(MAINNET, &ME, 4), Some(5), "its nonce stays held");
}

#[test]
fn one_host_alone_never_says_a_payment_is_replaced() {
    let mut l = Ledger::default();
    l.record(sent(MAINNET, 4, 1));
    for _ in 0..2 * REPLACED_AFTER {
        assert_eq!(l.judge(&[1; 32], reading(None, 100, 5, 5), 2_000), None);
    }
    assert_eq!(l.get(&[1; 32]).map(|s| s.fate), Some(Fate::Waiting));
}

#[test]
fn a_second_host_that_agrees_settles_it_and_one_that_holds_it_clears_the_doubt() {
    let (mut l, late) = (Ledger::default(), 1_000 + DROP_MS);
    l.record(sent(MAINNET, 4, 1));
    let gone = reading(None, 100, 4, 4);
    assert_eq!(l.judge(&[1; 32], gone, late), None);
    assert_eq!(l.doubted(MAINNET, &ME), Some("first"), "the next is asked elsewhere");
    assert_eq!(l.doubted(SEPOLIA, &ME), None);
    /* The second host holds it waiting: the doubt goes, and the first alone again is not enough. */
    assert_eq!(l.judge(&[1; 32], second(reading(None, 100, 4, 5)), late), None);
    assert_eq!(l.doubted(MAINNET, &ME), None);
    assert_eq!(l.judge(&[1; 32], gone, late), None);
    assert_eq!(l.judge(&[1; 32], gone, late), None, "the same host twice is one host");
    assert_eq!(l.judge(&[1; 32], second(gone), late), Some(Fate::Dropped));
    assert_eq!(l.doubted(MAINNET, &ME), None);
    assert!(l.doubts.is_empty(), "nothing is held once it is settled");
}
