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

//! A wait on a lock lock_responsive does not take (smp/long_wait.rs), run
//! as the kernel runs it on a model clock: quiet until REPORT_MS, then one
//! report naming the lock, the site and the time waited, never a second;
//! and the take noted at the site of the wait, so a later waiter can name
//! its holder.

use std::cell::{Cell, RefCell};
use std::panic::Location;

use super::long_wait::{LongWait, Watch};
use super::spin_watch::REPORT_MS;

type Said = (char, usize, u32, usize, u64);

thread_local! {
    static NOW: Cell<u64> = const { Cell::new(0) };
    static SAID: RefCell<Vec<Said>> = const { RefCell::new(Vec::new()) };
}

struct Model;

impl Watch for Model {
    fn now() -> u64 {
        NOW.with(Cell::get)
    }
    fn mark() -> usize {
        0x7000
    }
    fn report(lock: usize, site: &'static Location<'static>, sp: usize, ms: u64) {
        SAID.with(|s| s.borrow_mut().push(('r', lock, site.line(), sp, ms)));
    }
    fn note(lock: usize, site: &'static Location<'static>, sp: usize) {
        SAID.with(|s| s.borrow_mut().push(('n', lock, site.line(), sp, 0)));
    }
}

fn said() -> Vec<Said> {
    SAID.with(|s| s.take())
}

#[test]
fn a_long_wait_is_reported_once_and_its_take_noted() {
    NOW.with(|n| n.set(5_000));
    let lock = 0u64;
    let addr = &lock as *const u64 as usize;
    let (mut wait, line) = (LongWait::<Model>::begin(&lock), line!());
    NOW.with(|n| n.set(5_000 + REPORT_MS - 1));
    wait.again();
    assert!(said().is_empty(), "quiet before REPORT_MS");
    for late in [REPORT_MS, REPORT_MS + 7, 60 * REPORT_MS] {
        NOW.with(|n| n.set(5_000 + late));
        wait.again();
    }
    assert_eq!(said(), [('r', addr, line, 0x7000, REPORT_MS)], "one report, then none");
    wait.taken();
    assert_eq!(said(), [('n', addr, line, 0x7000, 0)], "the holder named at its site");
}

#[test]
fn a_short_wait_says_nothing_but_its_take() {
    NOW.with(|n| n.set(10));
    let lock = 0u8;
    let wait = LongWait::<Model>::begin(&lock);
    wait.taken();
    let notes = said();
    assert!(notes.len() == 1 && notes[0].0 == 'n', "{notes:?}");
}
