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

//! Every byte is one printable character and back; the ones the vocabulary
//! is full of are where GPT-2 put them.

use agent_tokens::bytes::{decode, encode, to_byte, to_char};

#[test]
fn every_byte_round_trips_through_its_character() {
    let all: Vec<u8> = (0..=255).collect();
    assert_eq!(decode(&encode(&all)), all);
    let chars: std::collections::BTreeSet<char> = all.iter().map(|b| to_char(*b)).collect();
    assert_eq!(chars.len(), 256);
    assert!(chars.iter().all(|c| !c.is_whitespace() && !c.is_control()));
}

#[test]
fn space_newline_and_tab_are_gpt2s() {
    assert_eq!((to_char(b' '), to_char(b'\n'), to_char(b'\t')), ('Ġ', 'Ċ', 'ĉ'));
    assert_eq!((to_char(b'a'), to_char(0xA1), to_char(0xAD)), ('a', '¡', 'Ń'));
    assert_eq!(to_byte('Ġ'), Some(b' '));
    assert_eq!(to_byte('日'), None);
    assert_eq!(decode("<|im_end|>日"), "<|im_end|>日".as_bytes());
}
