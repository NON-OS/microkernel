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
//! The bought listings the meter keeps for OWNED, and their file.

use nonos_nox_meter::buy::{decode_owned, encode_owned, owned_of, with_owned, Owned};
use nonos_nox_meter::buy::{MAX_OWNED, OWNED_FILE_LEN, OWNED_LEN};

fn row(chain_id: u64, listing: u8, order: u8) -> Owned {
    Owned { chain_id, listing_id: [listing; 32], order_id: [order; 32] }
}

#[test]
fn a_later_purchase_of_a_listing_replaces_the_earlier() {
    let all = with_owned(&[], row(1, 7, 1), MAX_OWNED).unwrap();
    let all = with_owned(&all, row(2, 7, 2), MAX_OWNED).unwrap();
    let all = with_owned(&all, row(1, 7, 3), MAX_OWNED).unwrap();
    assert_eq!(all, [row(2, 7, 2), row(1, 7, 3)]);
    assert_eq!(owned_of(&all, 1, &[7; 32]), Some(row(1, 7, 3)));
    assert_eq!(owned_of(&all, 2, &[7; 32]), Some(row(2, 7, 2)));
    assert_eq!(owned_of(&all, 1, &[8; 32]), None);
}

#[test]
fn a_full_table_takes_only_a_listing_it_holds() {
    let full: Vec<Owned> = (0..3).map(|i| row(1, i, i)).collect();
    assert_eq!(with_owned(&full, row(1, 9, 9), 3), None);
    assert_eq!(with_owned(&full, row(1, 0, 9), 3).unwrap().len(), 3);
}

#[test]
fn the_file_reads_back_and_refuses_anything_else() {
    let all: Vec<Owned> = (1..=MAX_OWNED as u8).map(|i| row(u64::from(i), i, i)).collect();
    let b = encode_owned(&all).unwrap();
    assert_eq!(b.len(), OWNED_FILE_LEN);
    assert_eq!(decode_owned(&b), Some(all.clone()));
    assert_eq!(decode_owned(&encode_owned(&[]).unwrap()), Some(Vec::new()));
    assert_eq!(encode_owned(&[all.as_slice(), &[row(1, 0, 0)]].concat()), None);
    let one = encode_owned(&all[..1]).unwrap();
    let mut stray = one.clone();
    stray[8 + OWNED_LEN] = 1;
    assert_eq!(decode_owned(&stray), None, "a byte past the rows");
    let mut zero_chain = one.clone();
    zero_chain[8..16].fill(0);
    assert_eq!(decode_owned(&zero_chain), None, "chain zero");
    for at in [0, 4, 6] {
        let mut bad = one.clone();
        bad[at] ^= 0xFF;
        assert_eq!(decode_owned(&bad), None, "header byte {at}");
    }
    assert_eq!(decode_owned(&one[..OWNED_FILE_LEN - 1]), None);
}
