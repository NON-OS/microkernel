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

//! Minor 4 of the re-review: the take of step 4 zeroes the dying runs of its
//! own account at most `RUN_STEPS` steps for each entry the account may
//! hold, then asks once more. Here every pause gives the same dying run its
//! frames back to zero, so only that bound ends the loop.

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::entry::State;
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage::work::UNIT_PAGES;
use super::stage_bounds::{Class, IMAGE_PAGES_MAX};
use crate::syscall::microkernel::errnos::ERRNO_NOMEM;

/// `RUN_STEPS` of flow.rs: every unit of the largest run, then its free.
const RUN_STEPS: usize = IMAGE_PAGES_MAX / UNIT_PAGES + 1;

#[test]
fn a_take_whose_dying_run_refills_at_each_pause_stops_at_its_bound() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let dying = take(&mut h, 10, &a, (Class::Open, pages(32))).expect("room");
    let _live = take(&mut h, 11, &a, (Class::Open, pages(16))).expect("room");
    assert!(pace(&mut h, &dying).is_ok());
    assert!(claim(&mut h, &dying, 1 << 20, 0).is_ok());
    drop(h.books.make_dying(10));
    let (_, entries) = Class::Open.entries();
    let bound = RUN_STEPS * entries;
    // Refills stop well past the bound, so a loop with none ends here too,
    // its entry freed and the take admitted, and this test fails.
    let mut refills = 0;
    h.at_pause = Some(Box::new(move |b| {
        if refills < 4 * bound {
            refills += 1;
            b.slots.iter_mut().flatten().filter(|e| e.state == State::Dying).for_each(|e| {
                e.zeroed = 0;
            });
        }
    }));
    assert_eq!(take(&mut h, 12, &a, (Class::Open, pages(16))).err(), Some(ERRNO_NOMEM));
    assert_eq!(h.pauses, bound, "one pause a step, every step of the bound");
    assert_eq!(h.freed(), 0, "the refilled run freed");
}
