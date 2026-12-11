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

//! A message out of its turn, of the wrong length, or for another round
//! ends the attempt, and so does a commitment sent back to its maker.

use alloc::vec::Vec;

use super::fixtures::{shower, typer, SHOWER, TYPER};
use crate::wire::{message, COMMIT, HELLO, OPEN, REPLY};
use crate::{MeshError, Shows, Types};

/// Both machines after the key exchange, and the first commitment.
fn exchanged(seed: u16) -> (Shows, Types, Vec<u8>) {
    let (mut a, hello) = shower(seed);
    let mut b = typer(seed, &a.code().shown());
    let reply = b.hear(&SHOWER, &hello).expect("hello").say.expect("a reply");
    let commit = a.hear(&TYPER, &reply).expect("reply").say.expect("a commitment");
    (a, b, commit)
}

#[test]
fn a_message_out_of_its_turn_ends_the_attempt() {
    let (mut a, hello) = shower(21);
    assert_eq!(a.hear(&TYPER, &hello).err(), Some(MeshError::Order), "its own hello");
    assert_eq!(a.hear(&TYPER, &hello).err(), Some(MeshError::Order), "and it is over");
    let (_, mut b, commit) = exchanged(21);
    let open = message(OPEN, 0, &[7; 32]);
    assert_eq!(b.hear(&SHOWER, &open).err(), Some(MeshError::Order), "an open before a commit");
    assert_eq!(b.hear(&SHOWER, &commit).err(), Some(MeshError::Order), "and it is over");
}

#[test]
fn a_message_of_the_wrong_length_or_round_ends_the_attempt() {
    for wrong in [
        message(COMMIT, 0, &[7; 31]),
        message(COMMIT, 0, &[7; 33]),
        message(COMMIT, 1, &[7; 32]),
        message(REPLY, 0, &[7; 32]),
        alloc::vec![COMMIT],
        Vec::new(),
    ] {
        let (_, mut b, _) = exchanged(22);
        assert_eq!(b.hear(&SHOWER, &wrong).err(), Some(MeshError::Order), "{wrong:?}");
    }
    let mut b = typer(22, "1234-5678");
    let short = message(HELLO, 0, &[1; 64]);
    assert_eq!(b.hear(&SHOWER, &short).err(), Some(MeshError::Order));
}

#[test]
fn a_commitment_sent_back_to_its_maker_proves_nothing() {
    let (mut a, _, commit) = exchanged(23);
    let open = a.hear(&TYPER, &commit).expect("its own commitment, taken as given").say;
    let open = open.expect("it opens its own");
    assert_eq!(a.hear(&TYPER, &open).err(), Some(MeshError::Code), "the side is under the HMAC");
}

#[test]
fn a_commitment_holds_for_one_side_one_round_and_one_digit() {
    let key = nsh_crypto::Secret::new([5; 32]);
    let made = |side, round, digit| crate::commit::commit(&key, side, round, digit, &[9; 32]);
    let base = made(crate::commit::SHOWS, 2, 4);
    assert_eq!(base, made(crate::commit::SHOWS, 2, 4));
    assert_ne!(base, made(crate::commit::TYPES, 2, 4));
    assert_ne!(base, made(crate::commit::SHOWS, 3, 4));
    assert_ne!(base, made(crate::commit::SHOWS, 2, 5));
}

#[test]
fn a_key_that_is_no_key_is_refused() {
    let mut b = typer(24, "1234-5678");
    let hello = message(HELLO, 0, &[0xff; nsh_crypto::EK_LEN]);
    assert_eq!(b.hear(&SHOWER, &hello).err(), Some(MeshError::Key));
}
