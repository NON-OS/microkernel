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
//! The lock waits for the disk: "no passphrase is set" is taken only from a
//! store that loaded and has no record, never from an error, a timeout, a
//! store still staging or one that gave up waiting for its disk. A live
//! stick that keeps nothing and has no store opens as it did.

use nonos_lock::wire::{Answer, Count, E_ACCES, E_BUSY, E_INVAL, E_NOMEM};

use crate::shell_lock::disk::{handed, says, Disk, Read, Store};
use crate::shell_lock::{Known, Lock};

const LOADED: Store = Store { code: 0, settled: true, early: true };
const EARLY: Store = Store { code: 0, settled: false, early: true };
const STAGING: Store = Store { code: 0, settled: false, early: false };
/// vfs gave up waiting for the disk past its wait and still looks.
const NO_DISK: Store = Store { code: 1, settled: true, early: true };
const DID_NOT_ANSWER: Store = Store { code: 2, settled: true, early: true };

#[test]
fn absent_is_believed_only_from_a_store_that_loaded() {
    assert_eq!(says(Read::Absent, Some(LOADED), true), Disk::Absent);
    assert_eq!(says(Read::Absent, Some(EARLY), true), Disk::Absent, "the lock records were walked");
    let damaged = Store { code: 14, ..LOADED };
    assert_eq!(says(Read::Absent, Some(damaged), true), Disk::Absent);
}

#[test]
fn an_error_a_timeout_or_a_late_disk_is_never_no_passphrase() {
    for store in [None, Some(STAGING), Some(NO_DISK), Some(DID_NOT_ANSWER)] {
        assert_eq!(says(Read::Absent, store, true), Disk::NotYet, "{store:?}");
        assert_eq!(says(Read::Failed, store, true), Disk::NotYet, "{store:?}");
    }
    assert_eq!(
        says(Read::Failed, Some(LOADED), true),
        Disk::NotYet,
        "a refused read of a loaded store"
    );
    let torn = Read::Record { usable: false };
    assert_eq!(says(torn, Some(LOADED), true), Disk::Absent, "a write cut short");
    assert_eq!(says(torn, Some(STAGING), true), Disk::NotYet);
    assert_eq!(says(Read::Record { usable: true }, None, true), Disk::Record);
}

#[test]
fn a_live_stick_with_no_store_is_never_held_at_the_lock() {
    assert_eq!(says(Read::Absent, Some(NO_DISK), false), Disk::Absent);
    assert_eq!(says(Read::Failed, Some(NO_DISK), false), Disk::Absent);
    assert_eq!(says(Read::Absent, Some(STAGING), false), Disk::NotYet, "until it settles");
    assert_eq!(says(Read::Record { usable: true }, Some(NO_DISK), false), Disk::Record);
}

#[test]
fn the_lock_waits_while_the_disk_has_not_said_and_asks_nothing() {
    let mut l = Lock::default();
    l.verifier.standing(false, &[]);
    assert!(l.verifier.waiting(), "the keyring is empty and the disk has not said");
    assert!(!l.verifier.ask_due(), "no passphrase is offered to choose");
    assert_eq!(l.verifier.due_write(), None);
    l.verifier.set_disk(Disk::NotYet);
    assert!(l.verifier.waiting());
    l.verifier.loaded(&[7, 7]);
    assert!(!l.verifier.waiting());
    assert_eq!(l.verifier.known(), Known::Set);
    assert!(l.offered(), "the record came back: lid and idle lock again");
}

#[test]
fn a_record_the_keyring_has_not_taken_keeps_the_lock_waiting() {
    let mut l = Lock::default();
    l.verifier.set_disk(Disk::Record);
    assert!(l.verifier.waiting(), "read, and the keyring never answered");
    assert!(l.verifier.ask_disk(), "it is read and handed over again");
    l.verifier.standing(false, &[]);
    assert!(l.verifier.waiting(), "the keyring holds none yet");
    assert!(!l.verifier.ask_due());
    l.verifier.standing(true, &[7]);
    assert!(!l.verifier.waiting() && l.offered());
    assert!(!l.verifier.ask_disk());
}

#[test]
fn only_a_final_refusal_of_the_keyring_is_no_passphrase() {
    let count = Count { failures: 1, wait_ms: 5 };
    for passing in [
        None,
        Some(Answer::Refused(E_ACCES)),
        Some(Answer::Refused(E_BUSY)),
        Some(Answer::Refused(E_NOMEM)),
        Some(Answer::Wait(count)),
        Some(Answer::Wrong(count, &[])),
    ] {
        assert_eq!(handed(passing.as_ref()), Disk::NotYet, "{passing:?}");
    }
    assert_eq!(handed(Some(&Answer::Done(&[]))), Disk::Record);
    assert_eq!(handed(Some(&Answer::Held)), Disk::Record);
    assert_eq!(handed(Some(&Answer::NoRecord)), Disk::Absent);
    assert_eq!(handed(Some(&Answer::Refused(E_INVAL))), Disk::Absent);
}

#[test]
fn a_settled_absent_opens_and_offers_once() {
    let mut l = Lock::default();
    l.verifier.standing(false, &[]);
    l.verifier.set_disk(Disk::Absent);
    assert!(!l.verifier.waiting());
    assert!(l.verifier.ask_due());
    assert!(!l.offered());
}

#[test]
fn the_shell_starts_locked_and_opens_only_after_the_disk() {
    let shell = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../capsule_desktop_shell/src/server/lock");
    let start = std::fs::read_to_string(shell.join("start.rs")).unwrap();
    assert!(start.contains("ctx.lock.held_for_disk = !was_locked && !ctx.lock.offered() && ctx.lock.verifier.waiting();"));
    assert!(start.contains("if was_locked || ctx.lock.offered() || ctx.lock.held_for_disk {"));
    let tick = std::fs::read_to_string(shell.join("tick.rs")).unwrap();
    assert!(tick.contains("start::disk(ctx);"));
    assert!(tick.contains("if ctx.lock.held_for_disk && !ctx.lock.verifier.waiting() {"));
    assert!(start.contains("ctx.lock.verifier.set_disk(handed(answer.as_ref()));"));
    assert!(start.contains("Some(blob) => load(ctx, &blob),"));
    let keep = std::fs::read_to_string(shell.join("keep.rs")).unwrap();
    assert!(keep.contains("Err(ReadFailed::Absent) => (Read::Absent, None),"));
    assert!(keep.contains("Err(_) => (Read::Failed, None),"));
}
