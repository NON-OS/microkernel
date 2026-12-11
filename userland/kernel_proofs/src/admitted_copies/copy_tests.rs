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

use super::copy_rule::{admit_copy, label_admitted, take_slot, CopyGrant, Parent, Refused, MAX_LIVE_COPIES};

fn measure(elf: &[u8]) -> [u8; 32] {
    *blake3::hash(elf).as_bytes()
}

const STD_TESTS: &[u8] = b"\x7fELF std_tests";
const SERVICE: &[u8] = b"\x7fELF a system service";

fn parent(registers_service: bool) -> Parent {
    Parent { measured: measure(STD_TESTS), holds: 0x1000_0000_0159, registers_service, copies_alive: 0 }
}

#[test]
fn a_program_re_running_itself_is_admitted_with_no_endpoint_unless_it_registers() {
    let admitted = Some((0x1000_0000_0059, 0x59));
    let copy = measure(STD_TESTS);
    assert_eq!(admit_copy(&parent(false), &copy, admitted), Ok(CopyGrant { caps: 0x1000_0000_0059, endpoint: false }));
    assert_eq!(admit_copy(&parent(true), &copy, admitted).map(|g| g.endpoint), Ok(true));
}

#[test]
fn a_parent_starting_another_programs_copy_is_refused() {
    let service = measure(SERVICE);
    assert_eq!(admit_copy(&parent(true), &service, Some((0x59, 0x59))), Err(Refused::NotSelf));
}

#[test]
fn an_unknown_program_or_a_missing_cap_is_refused() {
    let copy = measure(STD_TESTS);
    assert_eq!(admit_copy(&parent(false), &copy, None), Err(Refused::Unknown));
    let mut changed = STD_TESTS.to_vec();
    changed[5] ^= 1;
    assert_eq!(admit_copy(&parent(false), &measure(&changed), None), Err(Refused::Unknown), "a changed byte");
    let narrow = Parent { measured: copy, holds: 0x19, registers_service: false, copies_alive: 0 };
    assert_eq!(admit_copy(&narrow, &copy, Some((0x59, 0x59))), Err(Refused::MissingCap));
}

#[test]
fn copies_starting_copies_stop_at_the_live_limit() {
    let copy = measure(STD_TESTS);
    let admitted = Some((0x1000_0000_0059, 0x59));
    for alive in 0..MAX_LIVE_COPIES {
        let p = Parent { copies_alive: alive, ..parent(false) };
        assert!(admit_copy(&p, &copy, admitted).is_ok(), "copy {} of {MAX_LIVE_COPIES}", alive + 1);
    }
    let full = Parent { copies_alive: MAX_LIVE_COPIES, ..parent(false) };
    assert_eq!(admit_copy(&full, &copy, admitted), Err(Refused::Limit), "the next one");
    // Another program copy, or an unknown one, is refused for that first.
    assert_eq!(admit_copy(&full, &measure(SERVICE), admitted), Err(Refused::NotSelf));
}



#[test]
fn two_copy_spawns_racing_at_the_last_slot_take_it_once() {
    // The kernel counts and takes under one lock (live.rs, take): what each
    // spawn sees is the attested copies and the slots taken before it.
    let attested = MAX_LIVE_COPIES - 1;
    let mut in_flight = 0;
    let first = take_slot(attested, in_flight);
    if first {
        in_flight += 1;
    }
    let second = take_slot(attested, in_flight);
    assert!(first && !second, "one of the two takes the last slot");
    // The first lands: attested and its slot not yet given back, counted twice
    // for a moment, never less; then the slot is given back.
    assert!(!take_slot(attested + 1, in_flight));
    assert!(!take_slot(attested + 1, 0));
    // One ends: a slot is free again.
    assert!(take_slot(attested, 0));
}

#[test]
fn only_a_copy_carries_the_copy_label_and_a_copy_carries_it() {
    for name in ["copy", "copy.0123456789abcdef.1", "copy."] {
        assert!(!label_admitted(name, false), "{name}: a process that is no copy");
        assert!(label_admitted(name, true), "{name}: a copy");
    }
    for name in ["std_tests", "copyist", "local.0123.1", "foreign:sh", "app.copy"] {
        assert!(label_admitted(name, false), "{name}");
        assert!(!label_admitted(name, true), "{name}: a copy under another name");
    }
}

