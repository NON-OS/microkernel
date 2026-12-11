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

//! The gate of an enrol on the restore (early_rule.rs): shut until the
//! first op 14 of the boot, open after, and the record of an enrol asked
//! before written once a boot, however often refused.

use core::sync::atomic::AtomicBool;
use std::cell::RefCell;

use super::early_rule::{first_restore, record_once, restored, EARLY};

#[test]
fn two_refused_asks_give_exactly_one_record() {
    let noted = AtomicBool::new(false);
    let records = RefCell::new(Vec::new());
    for _ in 0..2 {
        record_once(&noted, |line| records.borrow_mut().push(line));
    }
    assert_eq!(records.into_inner(), vec![EARLY]);
    assert_eq!(EARLY, "release enrolment asked before the kept roots were restored; refused");
}

#[test]
fn a_new_boot_records_again() {
    let noted = AtomicBool::new(false);
    let mut n = 0;
    record_once(&noted, |_| n += 1);
    let next_boot = AtomicBool::new(false);
    record_once(&next_boot, |_| n += 1);
    assert_eq!(n, 2);
}

#[test]
fn enrolment_is_shut_until_the_first_restore_of_the_boot_and_open_after() {
    // The one test of the boot flag, a static as in the kernel.
    assert!(!restored(), "enrolment open before any restore");
    assert!(first_restore(), "the first restore of the boot refused");
    assert!(restored(), "enrolment still shut after the restore");
    assert!(!first_restore(), "a second restore of the boot taken");
    assert!(restored());
}
