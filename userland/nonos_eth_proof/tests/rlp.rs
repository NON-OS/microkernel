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

//! The RLP reader takes one encoding per value and refuses the others, and
//! never reads past what it was given.

use nonos_eth_proof::{list_items, next, single, Item, ProofError};

#[test]
fn canonical_items_read_with_their_bodies() {
    assert_eq!(single(&[0x05]).unwrap().body, &[0x05]);
    assert_eq!(single(&[0x80]).unwrap().body, &[] as &[u8]);
    assert_eq!(single(&[0x82, 0xab, 0xcd]).unwrap().body, &[0xab, 0xcd]);
    let mut long = vec![0xb8, 56];
    long.extend([7u8; 56]);
    assert_eq!(single(&long).unwrap().body.len(), 56);
    let list = single(&[0xc2, 0x01, 0x80]).unwrap();
    let mut out = [Item::EMPTY; 2];
    assert_eq!(list_items(list.body, &mut out), Ok(2));
}

#[test]
fn a_second_encoding_of_the_same_value_is_refused() {
    let refused: [&[u8]; 5] = [
        &[0x81, 0x05],       // a byte below 0x80 wrapped
        &[0xb8, 0x02, 1, 2], // a long form for a short length
        &[0xb9, 0x00, 0x38], // a length with a leading zero
        &[0xf8, 0x01, 0x80], // a long list form for a short list
        &[0x80, 0x00],       // something after the item
    ];
    for b in refused {
        assert_eq!(single(b).map(|i| i.body.len()), Err(ProofError::Rlp), "{b:02x?}");
    }
}

#[test]
fn a_length_past_the_end_is_refused_without_reading_it() {
    assert_eq!(next(&[0x83, 1, 2]).map(|_| ()), Err(ProofError::Rlp));
    assert_eq!(
        next(&[0xbf, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]).map(|_| ()),
        Err(ProofError::Rlp)
    );
    assert_eq!(next(&[]).map(|_| ()), Err(ProofError::Rlp));
}

#[test]
fn a_list_with_more_items_than_room_is_refused_not_cut() {
    let list = single(&[0xc3, 1, 2, 3]).unwrap();
    let mut out = [Item::EMPTY; 2];
    assert_eq!(list_items(list.body, &mut out), Err(ProofError::Rlp));
}
