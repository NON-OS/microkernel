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

//! What the shell says about the kept release roots: a line in the debug
//! record for each turn of the hand-over and each write; the toasts are in
//! toast.rs.

use nonos_lock::roots_wire::E_IO;
use nonos_lock::wire::{E_ACCES, E_EXIST, OK};

use super::found::Why;
use super::keep::Fail;

pub const KEPT: &[u8] = b"[SHELL] release roots: the new sealed list is on the disk\n";

/// The answer of the keyring to the hand-over; `file` when a file went,
/// `taken` when the boot is settled on what this shell handed.
pub fn answered(status: i32, file: bool, taken: bool) -> &'static [u8] {
    match (status, file, taken) {
        (OK, true, _) => b"[SHELL] release roots: the kept list was handed to the keyring\n",
        (OK, false, _) => b"[SHELL] release roots: no kept list on the disk, none handed over\n",
        (E_ACCES, _, _) => {
            b"[SHELL] release roots: the kernel refused the kept list, none restored\n"
        }
        (E_EXIST, _, true) => {
            b"[SHELL] release roots: the keyring had taken the hand-over of the round before\n"
        }
        (E_IO, _, _) => {
            b"[SHELL] release roots: the kernel could not derive its seal key; none \
restored, enrolment of release apps is shut and nothing is written this boot\n"
        }
        (E_EXIST, _, false) => {
            b"[SHELL] release roots: the keyring was settled before this shell handed \
anything over; nothing is written this boot\n"
        }
        _ => b"[SHELL] release roots: the hand-over was refused; nothing is written this boot\n",
    }
}

pub fn withheld(why: Why) -> &'static [u8] {
    match why {
        Why::Disk => {
            b"[SHELL] release roots: the store did not load whole, so a kept list may be \
on the disk unseen; none handed over, enrolment stays shut this boot\n"
        }
        Why::Empty => {
            b"[SHELL] release roots: the kept list is an empty file; none handed over, \
enrolment stays shut this boot\n"
        }
        Why::Oversized => {
            b"[SHELL] release roots: the kept list is longer than a hand-over carries; \
none handed over, enrolment stays shut this boot\n"
        }
        Why::Unreadable => {
            b"[SHELL] release roots: the kept list could not be read; none handed over, \
enrolment stays shut this boot\n"
        }
    }
}

pub fn failed(fail: Fail) -> &'static [u8] {
    match fail {
        Fail::Bounds => {
            b"[SHELL] release roots: the keyring offered a list out of bounds; not \
written, the record on the disk is the earlier one\n"
        }
        Fail::Amnesic => {
            b"[SHELL] release roots: this boot keeps nothing; the roots enrolled now \
end at the restart, and the roots removed now come back\n"
        }
        Fail::Store => {
            b"[SHELL] release roots: the store has not loaded a disk whole; the new list \
is not written until it has\n"
        }
        Fail::Stranger => {
            b"[SHELL] release roots: the record in the store is not the one handed over; \
it is left as it is and nothing is written this boot\n"
        }
        Fail::Write => {
            b"[SHELL] release roots: the new list was not written; the record on the \
disk is the earlier one\n"
        }
        Fail::Persist => {
            b"[SHELL] release roots: the new list was not persisted; the record on the \
disk is the earlier one\n"
        }
    }
}

/// The keyring answer to the ask for a newer list did not read as one.
pub const NO_STATE: &[u8] =
    b"[SHELL] release roots: the keyring answer to the ask for a newer list did not read\n";
