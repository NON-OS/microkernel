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
//! One password from two keyboards: a layout with a key for the letter, and
//! one that sends the letter and its accent apart, give one key. The vector
//! is of the outside tool of kat.rs, its password put in NFC by Python.

use alloc::string::String;

use super::{hex, words, TEST};
use crate::format::Refused;
use crate::normal::{normal, takes};
use crate::password::refused;

const KEY: &str = "ffeb17b035721511a57adda8c2f6b85c91ede901985dbd020b0d784d20d07e56";
const FILE: &str =
    "4e42414b01000001000301000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f5a5a5a5a4b\
510000bb0019aa81d30be453b9f67d3c7ae5406b84cd857bf316549112d036166b0f730a30a33e91a45b1a1e8fbbb607\
e379884a3b1a00987d14ee1115c8e10b4ef94eb6cfaaecc5e130b46a6e1f7d35b859b8c9476090707fb0358be0b0c2d3\
9092d0e685a5af20427df082a21ca4ac783d66b3d38cb20ab2ac8aa0ac6e01b5caf35372976f1462b2370f64a7bdf490\
74452458052b352ef1c73baf5129e215ed5938531e6466381cc36fff318d76466ed7afc7d6cf0ac3e582c5695261f849\
d66671c8594a4e9a9ca22fd6ea9f9756";
const WHOLE: &str = "Caf\u{e9} \u{e0} Gr\u{fc}n 12\u{20ac}";
const APART: &str = "Cafe\u{301} a\u{300} Gru\u{308}n 12\u{20ac}";

#[test]
fn a_password_typed_on_either_layout_opens_the_file() {
    let form = |p: &str| normal(p.as_bytes()).unwrap();
    assert_ne!(WHOLE, APART);
    assert_eq!(form(WHOLE).bytes(), form(APART).bytes());
    let salt = super::salt(0);
    let k = crate::seal::key(form(APART).bytes(), &salt, TEST, &mut || {}).unwrap();
    assert_eq!(k.as_slice(), hex(KEY).as_slice());
    let mark = (&[0x5a; 4], super::DAY);
    let made = crate::seal(&words(), APART.as_bytes(), &salt, mark, TEST, &mut || {});
    assert_eq!(made.unwrap(), hex(FILE), "the whole file");
    for p in [WHOLE, APART] {
        let mut out = [0u8; 512];
        let n = crate::open(&hex(FILE), p.as_bytes(), &mut out, &mut || {}).unwrap();
        assert_eq!(&out[..n], words().as_slice());
    }
    assert!(refused(WHOLE, APART).is_none(), "typed twice alike, on two layouts");
    let eleven = "e\u{301}".repeat(11);
    assert!(refused(&eleven, &eleven).is_some_and(|w| w.contains("12")), "11 letters, 22 codes");
}

#[test]
fn a_character_without_a_settled_form_is_refused_not_changed() {
    let strays = ["\u{301}abc", "a\u{327}", "e\u{301}\u{302}", "\u{1e9}", "\u{65e5}", "a\tb"];
    for p in strays {
        assert!(normal(p.as_bytes()).is_none(), "{p:?}");
    }
    assert!(normal(&[0xff, 0xfe]).is_none(), "not UTF-8");
    let long = "\u{65e5}".repeat(12);
    assert!(refused(&long, &long).is_some_and(|w| w.contains("character")));
    let r = crate::open(&hex(FILE), long.as_bytes(), &mut [0u8; 512], &mut || {});
    assert_eq!(r, Err(Refused::Locked), "it cannot be the password");
}

#[test]
fn every_pair_gives_a_letter_a_password_may_hold_and_keeps_it() {
    for (l, m, c) in crate::accents::PAIRS {
        let of = |u: u16| char::from_u32(u32::from(u)).unwrap();
        assert!(takes(of(l)) && !takes(of(m)) && takes(of(c)));
        let apart: String = [of(l), of(m)].iter().collect();
        let one = String::from(of(c));
        assert_eq!(normal(apart.as_bytes()).unwrap().bytes(), one.as_bytes());
        assert_eq!(normal(one.as_bytes()).unwrap().bytes(), one.as_bytes());
    }
}
