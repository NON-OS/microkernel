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

//! What the store shows at start and what the shell does with it: only a
//! file the store said is not there is handed over as no file; a file goes
//! byte for byte; an empty, oversized or unreadable one is held back.

use nonos_lock::roots_wire::{load_request, parse_load, Handed, OP_ROOTS_LOAD, ROOTS_MAX};
use nonos_lock::wire::HDR_LEN;

use super::fake::{clean, holding, Fake};
use super::files::{Read, Size};
use super::found::{find, Found, Why, NO_DISK, WHOLE};
use super::step::{step, Step};

fn seen(mut fake: Fake) -> Found {
    find(&mut fake, ROOTS_MAX)
}

#[test]
fn a_missing_file_on_a_settled_store_is_the_empty_state() {
    // A store that loaded whole, and a machine where no disk answered.
    for code in [WHOLE, NO_DISK] {
        let found = seen(Fake { store: Some((code, true, true)), ..clean() });
        assert_eq!(step(&found), Step::Hand(Handed::NoFile), "code {code}");
    }
    assert_eq!((WHOLE, NO_DISK), (0, 1));
}

#[test]
fn a_file_goes_to_the_keyring_byte_for_byte() {
    for len in [1, 1021, ROOTS_MAX] {
        let bytes: Vec<u8> = (0..len).map(|i| (i * 7) as u8).collect();
        let found = seen(holding(&bytes));
        let Step::Hand(handed) = step(&found) else { panic!("{len} bytes held back") };
        let req = load_request(4, 9, handed).expect("within the bound");
        assert_eq!(u16::from_le_bytes([req[4], req[5]]), OP_ROOTS_LOAD);
        assert_eq!(parse_load(&req[HDR_LEN..]), Some((9, Handed::File(&bytes[..]))));
    }
    // A file the early walk verified is handed whatever came later.
    let late = Fake { store: Some((2, true, true)), ..holding(&[5; 1021]) };
    assert_eq!(seen(late), Found::File(vec![5; 1021]));
}

#[test]
fn an_empty_or_oversized_file_is_held_back_unread() {
    let empty = Fake { size: Size::Is(0), read: Read::Bytes(Vec::new()), ..clean() };
    assert_eq!(seen(empty), Found::Refused(Why::Empty));
    let mut over = holding(&vec![1; ROOTS_MAX + 1]);
    let found = find(&mut over, ROOTS_MAX);
    assert_eq!(step(&found), Step::Withhold(Why::Oversized));
    assert!(over.asked.is_empty(), "an oversized file was read");
}

#[test]
fn a_file_that_does_not_read_whole_is_held_back() {
    let short = Fake { size: Size::Is(1021), read: Read::Bytes(vec![3; 1020]), ..clean() };
    assert_eq!(seen(short), Found::Refused(Why::Unreadable), "a short read");
    let long = Fake { size: Size::Is(1021), read: Read::Bytes(vec![3; 1022]), ..clean() };
    assert_eq!(seen(long), Found::Refused(Why::Unreadable), "a file that grew");
    let none = Fake { size: Size::Is(1021), read: Read::Refused, ..clean() };
    assert_eq!(seen(none), Found::Refused(Why::Unreadable), "a refused read");
    let unknown = Fake { size: Size::Unknown, ..clean() };
    assert_eq!(seen(unknown), Found::Refused(Why::Unreadable), "a refused stat");
}

#[test]
fn a_stat_or_read_with_no_answer_is_asked_again_and_is_never_no_file() {
    let stat = Fake { size: Size::NoAnswer, ..clean() };
    assert_eq!(step(&seen(stat)), Step::Quiet, "a stat with no answer");
    let read = Fake { size: Size::Is(1021), read: Read::NoAnswer, ..clean() };
    assert_eq!(step(&seen(read)), Step::Quiet, "a read with no answer");
}

#[test]
fn a_store_not_settled_is_waited_for_and_never_read_as_no_file() {
    assert_eq!(step(&seen(Fake { store: None, ..clean() })), Step::Quiet, "no answer");
    assert_eq!(seen(Fake { store: Some((0, false, false)), ..clean() }), Found::NotYet);
    // The early records are in, the rest is not: a file would be taken,
    // but "not there" waits for the whole store and its final code.
    for code in [WHOLE, NO_DISK] {
        let early = Fake { store: Some((code, false, true)), ..clean() };
        assert_eq!(step(&seen(early)), Step::Wait, "code {code}, the load still runs");
    }
    // Not even a file is taken before the early records are all in.
    assert_eq!(seen(Fake { store: Some((0, false, false)), ..holding(&[1; 1021]) }), Found::NotYet);
}

#[test]
fn a_store_that_did_not_load_whole_is_never_no_file() {
    // Every code of capsule_vfs blk/status.rs but "whole" and "no disk": a
    // transport or device failure, a table that does not decode, an entry
    // left out as damaged, and any code this shell does not know.
    for code in [2, 3, 6, 7, 8, 9, 10, 11, 12, 13, 99] {
        let flight = Fake { store: Some((code, false, true)), ..clean() };
        assert_eq!(seen(flight), Found::NotYet, "code {code} while the load still runs");
        let found = seen(Fake { store: Some((code, true, true)), ..clean() });
        assert_eq!(step(&found), Step::Withhold(Why::Disk), "code {code}, settled");
    }
}
