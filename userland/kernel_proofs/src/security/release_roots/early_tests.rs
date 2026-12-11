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

//! The record of an enrol asked before the kept roots were restored, as
//! the kernel early_rule.rs writes it: once a boot, however often refused.

use core::sync::atomic::AtomicBool;
use std::cell::RefCell;

use super::early_rule::{record_once, EARLY};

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
