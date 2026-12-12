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

//! The toasts (toast.rs): each fits whole and tells truly what the restart
//! does, a removal included, also when the writes of the boot have ended
//! or the kernel could not derive its seal key.

use nonos_lock::roots_wire::E_IO;
use nonos_lock::wire::{E_ACCES, E_EXIST, E_INVAL, OK};

use super::keep::Fail;
use super::removed::removal_waits;
use super::seen::Seen;
use super::standing::{Boot, Roots};
use super::toast::{handed, not_saved, write_failed, NOT_SAVED, REMOVAL_WAITS, SHUT, UNSAVED_BOOT};
use super::words::failed;

const FAILS: [Fail; 6] =
    [Fail::Bounds, Fail::Amnesic, Fail::Store, Fail::Stranger, Fail::Write, Fail::Persist];

/// A list of `roots`, the count at byte 16 and each root 32 bytes from 17.
fn list(roots: &[u8]) -> Vec<u8> {
    let mut l = vec![0u8; 17 + 12 * 81 + 32];
    l[16] = roots.len() as u8;
    for (i, r) in roots.iter().enumerate() {
        l[17 + i * 81..17 + i * 81 + 32].fill(*r);
    }
    l
}

#[test]
fn a_toast_fits_whole() {
    let item = include_str!("../../../capsule_desktop_shell/src/state/toast/item.rs");
    assert!(item.contains("pub const TOAST_TEXT_MAX: usize = 48;"));
    for toast in [NOT_SAVED, REMOVAL_WAITS, UNSAVED_BOOT, SHUT] {
        assert!(toast.len() <= 48, "{}", String::from_utf8_lossy(toast));
    }
}

#[test]
fn a_toast_never_tells_of_a_removal_as_if_it_ended_at_restart() {
    // A removed root not saved comes back at the restart: it is said so.
    assert_eq!(not_saved(true), REMOVAL_WAITS);
    assert_eq!(not_saved(false), NOT_SAVED);
    let says = |t: &[u8], w: &str| String::from_utf8_lossy(t).contains(w);
    assert!(says(REMOVAL_WAITS, "removed") && says(REMOVAL_WAITS, "returns at restart"));
    // Without a removal waiting, only roots new since the disk are lost.
    assert!(says(NOT_SAVED, "New release roots") && says(NOT_SAVED, "end at restart"));
    // Nothing written this boot: either way the change undoes.
    assert!(says(UNSAVED_BOOT, "changes") && says(UNSAVED_BOOT, "undo at restart"));
    assert!(says(failed(Fail::Amnesic), "roots removed now come back"));
}

#[test]
fn a_fail_that_ends_the_writes_tells_every_change_of_the_boot() {
    for fail in FAILS {
        for waits in [false, true] {
            let mut roots = Roots::default();
            roots.handing(Seen::List(list(&[1])));
            roots.answered(OK);
            assert!(roots.failed(1, fail));
            let toast = write_failed(fail, waits);
            if roots.boot() == Boot::Withheld {
                // No later list is offered, so none is told: the toast
                // must cover a removal made later this boot.
                assert!(!roots.offered(2, &list(&[])), "{fail:?}: a list after the end");
                assert_eq!(toast, UNSAVED_BOOT, "{fail:?}: a later removal untold");
            } else {
                assert_eq!(toast, not_saved(waits), "{fail:?}");
            }
        }
    }
}

#[test]
fn a_removal_after_a_stranger_record_is_covered_by_the_toast_of_the_boot() {
    // An enrol meets a record not handed over: only roots were added, yet
    // the toast says every change undoes, since a removal later this boot
    // is never offered, written, or told.
    let disk = Seen::List(list(&[1]));
    let mut roots = Roots::default();
    roots.handing(disk.clone());
    roots.answered(OK);
    let added = list(&[1, 2]);
    assert!(roots.offered(1, &added) && !removal_waits(&disk, &added));
    assert!(roots.failed(1, Fail::Stranger));
    assert_eq!(write_failed(Fail::Stranger, false), UNSAVED_BOOT);
    let removed = list(&[2]);
    assert!(removal_waits(&disk, &removed));
    assert!(!roots.offered(2, &removed), "the removal was offered after all");
}

#[test]
fn a_hand_over_the_kernel_could_not_check_says_enrolment_is_shut() {
    assert_eq!(handed(OK, true), None);
    assert_eq!(handed(E_ACCES, true), None);
    assert_eq!(handed(E_IO, false), Some(SHUT), "a key failure told as an undo");
    for status in [E_INVAL, E_EXIST] {
        assert_eq!(handed(status, false), Some(UNSAVED_BOOT));
    }
}
