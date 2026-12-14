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

//! The kernel watch of a long wait (smp/long_wait_kernel.rs) run on the host,
//! with the real table of takers (smp/spin_holders.rs) and a clock the test
//! sets: a wait past REPORT_MS reaches the stuck-spin report once, naming
//! the lock, the site and the time; and the take is noted as a writer at
//! the site of the wait, so a later waiter can name its holder.

use super::long_wait_kernel::LongWait;
use super::spin_holders::taker;
use super::spin_report::reports;
use super::spin_watch::REPORT_MS;
use crate::time::set_millis;

/// The frame mark is taken in the watch, a few frames below the caller.
const NEAR: usize = 64 * 1024;

#[test]
fn a_long_wait_reaches_the_report_and_its_take_the_table() {
    set_millis(9_000);
    let lock = 0u64;
    let addr = &lock as *const u64 as usize;
    let (mut wait, line) = (LongWait::begin(&lock), line!());
    set_millis(9_000 + REPORT_MS - 1);
    wait.again();
    assert!(reports().is_empty(), "quiet before REPORT_MS");
    set_millis(9_000 + REPORT_MS + 3);
    wait.again();
    wait.again();
    let said = reports();
    assert_eq!(said.len(), 1, "one report: {said:?}");
    let (at, at_line, sp, ms) = said[0];
    assert_eq!((at, at_line, ms), (addr, line, REPORT_MS + 3));
    assert!(sp.abs_diff(addr) < NEAR, "the waiting frame: {sp:#x} by {addr:#x}");
    assert!(taker(addr).is_none(), "not noted before the take");
    wait.taken();
    let (site, held_sp, shared) = taker(addr).expect("the take is noted");
    assert_eq!((site.line(), held_sp, shared), (line, sp, false));
    a_short_wait_is_not_reported_but_its_take_is_noted();
}

/// Run from the test above, not as its own test: the table of takers is
/// shared by every thread, and two locks may share a slot.
fn a_short_wait_is_not_reported_but_its_take_is_noted() {
    set_millis(40);
    let lock = 0u32;
    let addr = &lock as *const u32 as usize;
    let (wait, line) = (LongWait::begin(&lock), line!());
    wait.taken();
    assert!(reports().is_empty());
    let (site, _, shared) = taker(addr).expect("the take is noted");
    assert_eq!((site.line(), shared), (line, false));
}
