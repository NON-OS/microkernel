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

//! The password rules, the words a refusal says, and the header read back
//! from any bytes without a panic.

use crate::format::{Header, Refused, HEADER_LEN};
use crate::password::refused;

#[test]
fn a_password_needs_twelve_characters_typed_twice_alike() {
    assert!(refused("eleven chars", "eleven chars").is_none(), "12 characters");
    assert!(refused("short pass!", "short pass!").is_some(), "11");
    assert!(refused("ééééééééééé", "ééééééééééé").is_some(), "11 characters, 22 bytes");
    assert!(refused("long enough pass", "long enough pasz").is_some(), "not alike");
}

#[test]
fn each_refusal_says_something_of_its_own() {
    let all = [Refused::NotABackup, Refused::Version, Refused::Damaged, Refused::Locked];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a.said(), b.said());
        }
    }
}

#[test]
fn any_bytes_parse_without_a_panic_and_round_trip() {
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut buf = alloc::vec![0u8; 700];
    for round in 0..20_000 {
        let len = round % 700;
        for b in buf.iter_mut().take(len) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = x as u8;
        }
        if round % 3 == 0 && len >= HEADER_LEN {
            buf[..5].copy_from_slice(b"NBAK\x01");
        }
        if let Ok(h) = Header::parse(&buf[..len]) {
            assert_eq!(h.bytes()[..], buf[..HEADER_LEN]);
        }
    }
}
