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

//! Client authorization key lines: read in Tor's format, and refused.

use super::{vector, ADDR};
use crate::hex;
use crate::onion::client_auth::parse_key;
use alloc::string::String;
use alloc::vec::Vec;

#[test]
fn a_key_line_parses_in_tors_format() {
    let v = vector();
    let line = alloc::format!("{ADDR}:descriptor:x25519:{}", v["secret_b32"]);
    let key = parse_key(line.as_bytes()).expect("parses");
    assert_eq!(key.secret(), &[0x61; 32]);
    assert_eq!(
        key.identity.to_vec(),
        hex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
    );
    let suffixed =
        alloc::format!("{ADDR}.onion:descriptor:x25519:{}\n", v["secret_b32"].to_uppercase());
    assert!(parse_key(suffixed.as_bytes()).is_some(), "with the suffix, upper case and a newline");
}

#[test]
fn key_lines_that_are_refused() {
    let v = vector();
    let s = &v["secret_b32"];
    let bad: Vec<String> = alloc::vec![
        alloc::format!("{ADDR}:descriptor:ed25519:{s}"),
        alloc::format!("{ADDR}:intro:x25519:{s}"),
        alloc::format!("{ADDR}:descriptor:x25519:{}", &s[1..]),
        alloc::format!("{ADDR}:descriptor:x25519:{}b", &s[..51]),
        alloc::format!("{ADDR}:descriptor:x25519:{}", "a".repeat(52)),
        alloc::format!("{}:descriptor:x25519:{s}", &ADDR[1..]),
        alloc::format!("{ADDR}:descriptor:x25519"),
        alloc::format!("{ADDR}:descriptor:x25519:{s}:extra"),
    ];
    for line in bad {
        assert!(parse_key(line.as_bytes()).is_none(), "{line}");
    }
}
