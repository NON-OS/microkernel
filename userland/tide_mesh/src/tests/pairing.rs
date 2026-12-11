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

//! Two machines pair by the code one shows and the other is given, and
//! hold the same name and a sealed frame each way. A wrong code pairs
//! nothing, on either side, and ends the attempt.

use super::fixtures::{paired, run, shower, typer, SHOWER, TYPER};
use crate::MeshError;

#[test]
fn the_code_one_machine_shows_pairs_it_with_the_other() {
    let (mut a, mut b) = paired(1);
    assert_eq!(a.id(), b.id());
    assert_eq!((a.peer(), b.peer()), (Some(TYPER.from), Some(SHOWER.from)));
    let frame = a.seal(7, b"to the one that typed").expect("seals");
    assert_eq!(b.open(&SHOWER, &frame), Ok((7, b"to the one that typed".to_vec())));
    let frame = b.seal(9, b"").expect("seals");
    assert_eq!(a.open(&TYPER, &frame), Ok((9, alloc::vec::Vec::new())));
    assert_ne!(paired(2).0.id(), a.id(), "another attempt is another pair");
}

#[test]
fn a_frame_opens_once_in_its_place_and_only_on_the_other_machine() {
    let (mut a, mut b) = paired(3);
    let first = a.seal(1, b"one").expect("seals");
    let second = a.seal(1, b"two").expect("seals");
    assert_eq!(a.open(&TYPER, &first).err(), Some(MeshError::Damaged), "not its own frame");
    assert_eq!(b.open(&SHOWER, &second).err(), Some(MeshError::Damaged), "out of its place");
    assert_eq!(b.open(&SHOWER, &first).err(), Some(MeshError::Damaged), "nothing after opens");
}

#[test]
fn a_changed_frame_does_not_open() {
    for at in [0, 3, 4, 9, 22] {
        let (mut a, mut b) = paired(4);
        let mut frame = a.seal(1, b"a thought").expect("seals");
        frame[at] ^= 1;
        assert_eq!(b.open(&SHOWER, &frame).err(), Some(MeshError::Damaged), "byte {at}");
    }
    let (mut a, mut b) = paired(4);
    let frame = a.seal(1, b"a thought").expect("seals");
    assert_eq!(b.open(&SHOWER, &frame[..frame.len() - 1]).err(), Some(MeshError::Damaged));
}

#[test]
fn a_wrong_code_pairs_nothing_and_ends_the_attempt() {
    let (mut a, hello) = shower(5);
    let shown = a.code().shown();
    for at in [0, 5, 8] {
        let (mut a, hello) = shower(5);
        let mut wrong = shown.clone().into_bytes();
        wrong[at] = if wrong[at] == b'9' { b'0' } else { wrong[at] + 1 };
        let wrong = core::str::from_utf8(&wrong).expect("digits");
        let mut b = typer(5, wrong);
        assert_eq!(run(&mut a, &mut b, hello).err(), Some(MeshError::Code), "digit at {at}");
    }
    let mut b = typer(5, "0000-0000");
    assert_ne!(shown, "0000-0000");
    assert_eq!(run(&mut a, &mut b, hello.clone()).err(), Some(MeshError::Code));
    assert_eq!(b.hear(&SHOWER, &hello).err(), Some(MeshError::Order), "the attempt is over");
}

#[test]
fn dead_randomness_makes_no_machine() {
    let fresh = |kem, nonces| crate::ShowsFresh { kem, code: [3; 32], nonces };
    assert_eq!(crate::Shows::new(fresh([0; 32], [1; 32])).err(), Some(MeshError::Key));
    assert_eq!(crate::Shows::new(fresh([1; 32], [0; 32])).err(), Some(MeshError::Key));
    let code = || crate::Code::typed("12345678").expect("eight digits");
    let fresh = |kem, nonces| crate::TypesFresh { kem, nonces };
    assert_eq!(crate::Types::new(code(), fresh([0; 64], [1; 32])).err(), Some(MeshError::Key));
    assert_eq!(crate::Types::new(code(), fresh([1; 64], [0; 32])).err(), Some(MeshError::Key));
}
