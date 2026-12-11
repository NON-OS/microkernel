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

//! What the shell may write on after the hand-over: only the record it
//! handed over itself, and nothing once the store showed another.

use nonos_lock::wire::{E_ACCES, E_EXIST};

use super::fake::holding;
use super::keep::Fail;
use super::seen::Seen;
use super::standing::{Boot, Roots};

#[test]
fn a_keyring_settled_before_counts_only_for_the_same_hand_over_asked_again() {
    // The first thing this shell hears: what the keyring was given is not
    // known here, so nothing is written.
    let mut roots = Roots::default();
    roots.handing(Seen::List(vec![1; 1021]));
    roots.answered(E_EXIST);
    assert_eq!(roots.boot(), Boot::Withheld, "an unknown hand-over was written on");
    // A round with no answer, then the same again: the keyring took it.
    let mut roots = Roots::default();
    roots.handing(Seen::List(vec![1; 1021]));
    roots.handing(Seen::List(vec![1; 1021]));
    roots.answered(E_EXIST);
    assert_eq!(roots.boot(), Boot::Handed);
    assert_eq!(roots.guard().pass(&mut holding(&[1; 1021])), Ok(()));
    // The store moved between the two rounds: which one was taken is not known.
    let mut roots = Roots::default();
    roots.handing(Seen::Nothing);
    roots.handing(Seen::List(vec![1; 1021]));
    roots.answered(E_EXIST);
    assert_eq!(roots.boot(), Boot::Withheld);
}

#[test]
fn the_first_write_is_checked_against_what_was_handed_over() {
    let mut roots = Roots::default();
    roots.handing(Seen::List(vec![1; 1021]));
    roots.answered(E_ACCES);
    assert_eq!(roots.guard().pass(&mut holding(&[2; 1021])), Err(Fail::Stranger));
    // A record that was not handed over ends the writes of the boot.
    assert!(roots.offered(1, &[3; 1021]));
    assert!(roots.failed(1, Fail::Stranger));
    assert_eq!(roots.boot(), Boot::Withheld);
    assert!(!roots.offered(1, &[3; 1021]), "tried again over a record never handed over");
}
