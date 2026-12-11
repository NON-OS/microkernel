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

//! The kept release roots on the wire (`nonos_lock::roots_wire`): each
//! request read back as built, a file of any length up to the bound carried
//! byte for byte, and anything out of shape refused.

use nonos_lock::roots_wire::*;
use nonos_lock::wire::{HDR_LEN, OPS as LOCK_OPS};

fn body(req: &[u8], op: u16) -> &[u8] {
    assert_eq!(u16::from_le_bytes([req[4], req[5]]), op, "another op");
    &req[HDR_LEN..]
}

#[test]
fn a_file_is_carried_as_read_and_no_file_as_none() {
    for len in [0, 1, 1029, ROOTS_MAX] {
        let file = vec![0xA5u8; len];
        let req = load_request(9, 44, Handed::File(&file)).expect("within the bound");
        assert_eq!(u32::from_le_bytes(req[..4].try_into().unwrap()), 9, "seq");
        assert_eq!(parse_load(body(&req, OP_ROOTS_LOAD)), Some((44, Handed::File(&file[..]))));
    }
    let none = load_request(2, 44, Handed::NoFile).unwrap();
    assert_eq!(parse_load(body(&none, OP_ROOTS_LOAD)), Some((44, Handed::NoFile)));
}

#[test]
fn a_file_past_the_bound_is_not_framed() {
    assert!(load_request(1, 1, Handed::File(&vec![0; ROOTS_MAX + 1])).is_none());
}

#[test]
fn a_load_out_of_shape_is_refused() {
    let mut b = 44u32.to_le_bytes().to_vec();
    assert!(parse_load(&b).is_none(), "no kind");
    b.push(KIND_NONE);
    b.push(1);
    assert!(parse_load(&b).is_none(), "no file with bytes");
    b[4] = 7;
    assert!(parse_load(&b).is_none(), "an unknown kind");
    let mut long = 44u32.to_le_bytes().to_vec();
    long.push(KIND_FILE);
    long.extend(vec![0u8; ROOTS_MAX + 1]);
    assert!(parse_load(&long).is_none(), "a file past the bound");
}

#[test]
fn a_state_asks_with_the_generation_written_and_reads_back_the_newer_bytes() {
    let req = state_request(3, 44, 0x0102_0304_0506_0708);
    assert_eq!(parse_state(body(&req, OP_ROOTS_STATE)), Some((44, 0x0102_0304_0506_0708)));
    assert!(parse_state(&[0; 11]).is_none() && parse_state(&[0; 13]).is_none());
    let answer = state_answer(9, &[1, 2, 3]);
    assert_eq!(parse_state_answer(&answer), Some((9, &[1u8, 2, 3][..])));
    assert_eq!(parse_state_answer(&state_answer(9, &[])), Some((9, &[][..])), "nothing newer");
    assert!(parse_state_answer(&[0; 7]).is_none());
}

#[test]
fn the_roots_ops_are_their_own() {
    assert_eq!((OP_ROOTS_LOAD, OP_ROOTS_STATE), (36, 37));
    assert!(OPS.iter().all(|op| !LOCK_OPS.contains(op)), "an op shared with the lock");
}
