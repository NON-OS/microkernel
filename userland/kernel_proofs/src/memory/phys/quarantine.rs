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

//! The quarantine of the kernel for the host: the same rules (quarantine_rule.rs,
//! quarantine_lent.rs) over a record of this thread, so each test sets the
//! holds the free and the claim meet. The kernel keeps it behind a spin
//! lock and a flag; the answers are the same.

use std::cell::RefCell;

#[path = "../../../../../src/memory/phys/quarantine_lent.rs"]
mod lent;
#[path = "../../../../../src/memory/phys/quarantine_rule.rs"]
mod rule;
#[path = "../../../../../src/memory/phys/quarantine_scrub.rs"]
mod walk;

pub(crate) use lent::Swallowed;

thread_local! {
    static HELD: RefCell<lent::Held> = const { RefCell::new(lent::Held::new()) };
}

/// Hold `[start, start + len)` for good.
pub(crate) fn hold(start: u64, len: u64) {
    HELD.with(|h| rule::add(&mut h.borrow_mut().kept, start, len));
}

/// No hold and no record: the state of every machine whose devices answer.
pub(crate) fn clear() {
    HELD.with(|h| *h.borrow_mut() = lent::Held::new());
}

/// As the kernel: true when the free is swallowed.
pub(crate) fn swallow(f: Swallowed) -> bool {
    HELD.with(|h| h.borrow_mut().swallow(f) != lent::Swallow::Free)
}

/// As the kernel: the last byte of `[start, start + len)` a hold meets.
pub(crate) fn held_top(start: u64, len: u64) -> Option<u64> {
    HELD.with(|h| h.borrow().top_met(start, len))
}

/// The kernel's walk of the runs, its lock free after `held_for` tries: what
/// it scrubbed, and its answer. It may ask to go on `patience` times.
pub(crate) fn scrubbed(any: bool, held_for: u32, patience: u32) -> (Vec<(u64, u64)>, bool) {
    let (mut out, mut tries, mut asked) = (Vec::new(), 0, 0);
    let done = HELD.with(|h| {
        let take = || {
            tries += 1;
            (tries > held_for).then(|| h.borrow())
        };
        let again = || {
            asked += 1;
            asked <= patience
        };
        walk::scrub_runs(any, take, |start, len| out.push((start, len)), again)
    });
    (out, done)
}

/// Hold `[start, start + len)` for a lend, as `hold_lent`.
pub(crate) fn hold_lent(start: u64, len: u64) {
    HELD.with(|h| h.borrow_mut().lent.push((start, len)));
}

/// The lend on `[start, start + len)` ends: the recorded frees now due, for
/// the test to make as `release_lent` makes them.
pub(crate) fn release_lent(start: u64, len: u64) -> Vec<Swallowed> {
    HELD.with(|h| h.borrow_mut().release(start, len))
}
