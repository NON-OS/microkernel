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
//! first op 14 of the boot settled it, open after unless the seal key could
//! not be derived, sealing shut too for a list no TPM answered for, and
//! the record of an enrol asked before written once a
//! boot, however often refused.

use core::sync::atomic::AtomicBool;
use std::cell::RefCell;

use super::early_rule::{record_once, restored, Gate, Key, EARLY};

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
    for key in [Key::Unasked, Key::Held] {
        let gate = Gate::boot();
        assert!(!gate.open(), "enrolment open before any restore");
        assert!(gate.first(), "the first restore of the boot refused");
        assert!(!gate.open(), "enrolment open before the restore settled");
        gate.settle(key);
        assert!(gate.open() && gate.may_seal(), "{key:?}: still shut after the restore");
        assert!(!gate.first(), "a second restore of the boot taken");
    }
    assert!(!restored(), "the gate of the boot open before any restore");
}

#[test]
fn a_key_that_could_not_be_derived_shuts_enrolment_and_seals_for_the_boot() {
    let gate = Gate::boot();
    assert!(gate.first() && gate.may_seal());
    gate.settle(Key::Failed);
    assert!(!gate.open(), "enrolment opened on a key that failed");
    assert!(!gate.may_seal(), "a list may be sealed over the file this boot");
    // Nothing later in the boot opens it again.
    gate.settle(Key::Held);
    assert!(!gate.open() && !gate.may_seal(), "the shut gate reopened");
    assert!(!gate.first());
}

#[test]
fn a_list_no_tpm_answered_for_is_never_sealed_over_this_boot() {
    // The driver answers "no TPM" for a part that is there and fails too:
    // a key derived later in the boot must not seal over the list.
    let gate = Gate::boot();
    assert!(gate.first());
    gate.settle(Key::Unchecked);
    assert!(gate.open(), "enrolment shut on a machine with no TPM");
    assert!(!gate.may_seal(), "a list may be sealed over the unchecked file");
    gate.settle(Key::Held);
    assert!(!gate.may_seal(), "the seal reopened later in the boot");
}
