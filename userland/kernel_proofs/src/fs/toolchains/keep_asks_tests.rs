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

//! One ask of the toolchain list for a pass (src/fs/toolchains/keep_asks.rs):
//! a call that starts no pass lets the next one start, every pass counts
//! toward the bound, and a caller arriving during a pass starts none.

use std::cell::Cell;

use super::keep_asks::{Asked, Asks};
use super::keep_rule::TRIES;

/// A call held by the wait leaves the list free: the next call past the
/// wait runs a pass. Left marked running, every later call was held and
/// the list answered EIO for the whole boot.
#[test]
fn a_call_that_starts_no_pass_holds_no_later_one_back() {
    let asks = Asks::new();
    let ran = Cell::new(0);
    let pass = |kept: bool| {
        ran.set(ran.get() + 1);
        kept
    };
    assert_eq!(asks.ask(0, || pass(false)), Asked::Missed);
    assert_eq!(asks.ask(500, || pass(true)), Asked::Held, "a pass inside its wait");
    assert_eq!(asks.ask(999, || pass(true)), Asked::Held);
    assert_eq!(asks.ask(1_000, || pass(true)), Asked::Kept, "held for good by a held call");
    assert_eq!(ran.get(), 2);
}

/// A caller asking every millisecond of an hour starts `TRIES` passes and
/// hears the last one spent once; uncounted passes were a storm.
#[test]
fn every_pass_counts_and_the_boot_starts_at_most_tries() {
    let asks = Asks::new();
    let (ran, mut spent, mut at) = (Cell::new(0u32), 0, Vec::new());
    for now in 0..3_600_000u64 {
        match asks.ask(now, || {
            ran.set(ran.get() + 1);
            false
        }) {
            Asked::Spent => spent += 1,
            Asked::Missed => at.push(now),
            Asked::Held => {}
            Asked::Kept => panic!("no pass kept a disk"),
        }
    }
    assert_eq!((ran.get(), spent), (TRIES, 1));
    assert_eq!(at, [0, 1_000, 3_000, 7_000, 15_000, 31_000, 63_000, 127_000, 191_000]);
}

/// A caller arriving while a pass runs starts none of its own.
#[test]
fn a_caller_during_a_pass_starts_none() {
    let asks = Asks::new();
    let inner = Cell::new(None);
    let outer = asks.ask(0, || {
        inner.set(Some(asks.ask(0, || panic!("a second pass at once"))));
        true
    });
    assert_eq!((outer, inner.get()), (Asked::Kept, Some(Asked::Held)));
    assert_eq!(asks.ask(5_000, || true), Asked::Kept, "the first pass left the list held");
}
