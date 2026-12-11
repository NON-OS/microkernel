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

//! The check before the first write: the store has loaded a disk whole
//! and shows exactly what was handed over. A list on a disk that binds
//! after a hand-over of no file is never written over.

use nonos_lock::roots_wire::{Handed, ROOTS_MAX};

use super::fake::{clean, holding, Fake};
use super::files::{Read, Size};
use super::keep::{keep, Fail};
use super::seen::{Guard, Seen, WALKED};
use super::step::carried;

const TOUCH: [&str; 4] = ["dirs", "unlink", "write", "persist"];

fn first_write(seen: Seen, mut fake: Fake) -> (Result<(), Fail>, Vec<&'static str>) {
    let out = keep(&mut fake, &mut Guard::new(seen), &[9; 1021], ROOTS_MAX);
    fake.asked.retain(|a| TOUCH.contains(a));
    (out, fake.asked)
}

#[test]
fn a_list_that_appears_after_a_hand_over_of_no_file_is_never_written_over() {
    // The stick bound late: the store now holds a list nobody handed over.
    let (out, touched) = first_write(carried(Handed::NoFile), holding(&[1; 1021]));
    assert_eq!(out, Err(Fail::Stranger));
    assert!(touched.is_empty(), "the unseen list was let go or written over: {touched:?}");
}

#[test]
fn nothing_is_written_until_the_store_loaded_a_disk_whole() {
    let states = [None, Some((0, false, true)), Some((1, true, true)), Some((2, true, true))];
    for store in
        states.into_iter().chain([3, 6, 7, 8, 10, 11, 12, 13].map(|c| Some((c, true, true))))
    {
        let (out, touched) = first_write(Seen::Nothing, Fake { store, ..clean() });
        assert_eq!(out, Err(Fail::Store), "{store:?}");
        assert!(touched.is_empty(), "{store:?}: written before the disk was in");
    }
    for code in WALKED {
        let (out, touched) =
            first_write(Seen::Nothing, Fake { store: Some((code, true, true)), ..clean() });
        assert_eq!((out, &touched[..]), (Ok(()), &TOUCH[..]), "code {code}");
    }
    assert_eq!(WALKED, [0, 9]);
}

#[test]
fn a_record_that_is_not_the_one_handed_over_is_never_written_over() {
    let was = Seen::List(vec![1; 1021]);
    let mut other = vec![1; 1021];
    other[1020] = 2;
    let moved = [holding(&other), holding(&[1; 1020]), holding(&[1; 1022]), clean()];
    for (i, fake) in moved.into_iter().enumerate() {
        let (out, touched) = first_write(was.clone(), fake);
        assert_eq!(out, Err(Fail::Stranger), "case {i}");
        assert!(touched.is_empty(), "case {i}: {touched:?}");
    }
    let dir = Fake { size: Size::Unknown, ..clean() };
    assert_eq!(first_write(was.clone(), dir).0, Err(Fail::Stranger), "a refused stat");
    let refused = Fake { read: Read::Refused, ..holding(&[1; 1021]) };
    assert_eq!(first_write(was.clone(), refused).0, Err(Fail::Stranger), "a refused read");
    assert_eq!(first_write(was, holding(&[1; 1021])).0, Ok(()), "the record handed over");
}

#[test]
fn a_check_with_no_answer_is_tried_again_and_touches_nothing() {
    let stat = Fake { size: Size::NoAnswer, ..clean() };
    let read = Fake { read: Read::NoAnswer, ..holding(&[1; 1021]) };
    for (seen, fake) in [(Seen::Nothing, stat), (Seen::List(vec![1; 1021]), read)] {
        let (out, touched) = first_write(seen, fake);
        assert_eq!(out, Err(Fail::Store));
        assert!(touched.is_empty());
    }
}

#[test]
fn once_passed_the_file_is_the_one_this_shell_wrote() {
    let mut guard = Guard::new(Seen::Nothing);
    let mut fake = Fake { write_ok: false, ..clean() };
    assert_eq!(keep(&mut fake, &mut guard, &[9; 1021], ROOTS_MAX), Err(Fail::Write));
    // The next round finds the half-written file of this shell, not a stranger.
    let mut fake = holding(&[9; 510]);
    assert_eq!(keep(&mut fake, &mut guard, &[9; 1021], ROOTS_MAX), Ok(()));
    // A check that failed is made again.
    let mut guard = Guard::new(Seen::Nothing);
    let mut fake = Fake { store: Some((1, true, true)), ..clean() };
    assert_eq!(keep(&mut fake, &mut guard, &[9; 1021], ROOTS_MAX), Err(Fail::Store));
    assert_eq!(
        keep(&mut holding(&[1; 1021]), &mut guard, &[9; 1021], ROOTS_MAX),
        Err(Fail::Stranger)
    );
}
