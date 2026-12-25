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

//! A driver end in one word (src/hardware/block_device/end_word.rs): read
//! back whole, believed only from the pid init spawned, and what each
//! status comes to.

use super::boot_class::End;
use super::end_word::{believed, end_of, pack, unpack, Codes, Rec};
use crate::driver_end::end_rule::{EXIT_ABSENT, EXIT_EMPTY, EXIT_GAVE_UP};

const CODES: Codes = Codes { absent: EXIT_ABSENT, empty: EXIT_EMPTY, gave_up: EXIT_GAVE_UP };

fn exit(pid: u32, status: i32) -> Rec {
    Rec { pid, status, by_signal: false, refused: false, left_out: false }
}

#[test]
fn an_end_reads_back_as_written() {
    assert_eq!(unpack(0), None, "no end yet");
    let ends = [
        exit(1, 0),
        exit(u32::MAX, -1),
        exit(7, i32::from(i16::MAX)),
        exit(7, i32::from(i16::MIN) + 1),
        Rec { by_signal: true, ..exit(9, 11) },
        Rec { refused: true, ..exit(0, 0) },
        Rec { left_out: true, ..exit(0, 0) },
    ];
    for r in ends {
        assert_eq!(unpack(pack(r)), Some(r), "{r:?}");
    }
    for status in [i32::MAX, i32::MIN, 70_000, i32::from(i16::MIN)] {
        let back = unpack(pack(exit(3, status))).map(|r| r.status);
        assert_eq!(back, Some(i32::MIN), "{status} past the word");
    }
}

#[test]
fn an_end_is_believed_only_from_the_spawned_pid() {
    let e = exit(40, EXIT_EMPTY);
    assert!(believed(&e, 40, 0), "the state holds the pid");
    assert!(believed(&e, 0, 40), "bound before the state was cleared");
    assert!(!believed(&e, 0, 0), "a name alone");
    assert!(!believed(&e, 41, 39), "another process under the name");
    assert!(!believed(&exit(0, EXIT_EMPTY), 0, 0), "no pid");
    assert!(believed(&Rec { refused: true, ..exit(0, 0) }, 0, 0), "init could not spawn it");
    assert!(believed(&Rec { left_out: true, ..exit(0, 0) }, 0, 0), "init left it out");
}

#[test]
fn each_status_comes_to_its_end() {
    assert_eq!(end_of(EXIT_ABSENT, false, &CODES), End::Absent);
    assert_eq!(end_of(EXIT_EMPTY, false, &CODES), End::Empty);
    assert_eq!(end_of(EXIT_GAVE_UP, true, &CODES), End::Fault, "a signal");
    assert_eq!(end_of(EXIT_GAVE_UP, false, &CODES), End::GaveUp, "a give-up read as empty");
    assert_eq!(end_of(0, false, &CODES), End::Other(0));
    assert_eq!(end_of(1, false, &CODES), End::Other(1));
}
