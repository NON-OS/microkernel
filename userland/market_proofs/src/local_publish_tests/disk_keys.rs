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

//! The trusted keys file: read back as written, and refused whole when it
//! is damaged, short, long or of another kind.

use crate::local_keep::{decode_keys, encode_keys, KeysRefused, KEYS_FILE_MAX};

fn keys(n: u8) -> Vec<[u8; 32]> {
    (0..n).map(|i| [i.wrapping_add(1); 32]).collect()
}

#[test]
fn a_keys_file_reads_back_as_written() {
    for n in [0, 1, 2, 16] {
        let file = encode_keys(&keys(n));
        assert!(file.len() <= KEYS_FILE_MAX);
        assert_eq!(decode_keys(&file), Ok(keys(n)));
    }
}

#[test]
fn past_sixteen_keys_the_rest_are_not_written() {
    let file = encode_keys(&keys(20));
    assert_eq!(file.len(), KEYS_FILE_MAX);
    assert_eq!(decode_keys(&file), Ok(keys(16)));
}

#[test]
fn a_damaged_keys_file_is_refused() {
    let mut file = encode_keys(&keys(2));
    file.pop();
    assert_eq!(decode_keys(&file), Err(KeysRefused::Length));
    let mut twice = encode_keys(&keys(1));
    twice.extend_from_slice(&keys(1)[0]);
    assert_eq!(decode_keys(&twice), Err(KeysRefused::Repeated));
}

#[test]
fn a_short_keys_file_is_refused() {
    let file = encode_keys(&[]);
    for len in 0..file.len() {
        assert_eq!(decode_keys(&file[..len]), Err(KeysRefused::Length));
    }
}

#[test]
fn a_keys_file_past_sixteen_keys_is_refused() {
    let mut file = encode_keys(&keys(16));
    file.extend_from_slice(&[0xEE; 32]);
    assert_eq!(decode_keys(&file), Err(KeysRefused::Length));
}

#[test]
fn a_keys_file_of_another_magic_is_refused() {
    let mut file = encode_keys(&keys(1));
    file[0] ^= 1;
    assert_eq!(decode_keys(&file), Err(KeysRefused::Magic));
}
