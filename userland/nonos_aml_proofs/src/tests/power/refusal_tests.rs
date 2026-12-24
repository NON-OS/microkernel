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

//! A battery's _BST, _BIF and _BIX of the wrong shape: too few elements,
//! an element of the wrong type, a package nested where a number belongs,
//! or no package at all. A package too short, or a _BST whose state word
//! cannot be read, is refused whole; any other element that is not a
//! number that fits 32 bits reads as unknown, and a text that is not a
//! string or buffer as empty, with the rest of the package kept. The fuzz
//! target battery holds all of it; these are the cases by name.

use crate::object::Object;
use crate::power::{parse_bif, parse_bix, parse_bst};

fn n(v: u64) -> Object {
    Object::Integer(v)
}

fn pkg(e: Vec<Object>) -> Object {
    Object::package(e)
}

fn nested(depth: usize, inner: Object) -> Object {
    (0..depth).fold(inner, |o, _| pkg(vec![o]))
}

/// Discharging at 1500, 30000 left, 11100 mV.
fn bst() -> Vec<Object> {
    [1, 1500, 30000, 11100].map(n).to_vec()
}

fn bif() -> Vec<Object> {
    let mut e = [0, 50000, 45000, 1, 11100, 4500, 1500, 100, 100].map(n).to_vec();
    e.extend([b"MODEL" as &[u8], b"1", b"LION", b"OEM"].map(Object::string));
    e
}

/// Not a number that fits 32 bits: each read as unknown, or refused.
fn wrong() -> [Object; 6] {
    [
        Object::string(b"1500"),
        Object::buffer(vec![0xDC, 0x05]),
        pkg(vec![n(1500)]),
        nested(8, n(1500)),
        Object::Uninit,
        n(1 << 32),
    ]
}

#[test]
fn a_bst_too_short_or_with_no_state_word_is_refused_whole() {
    assert!(parse_bst(&pkg(bst())).is_some());
    assert_eq!(parse_bst(&pkg(bst()[..3].to_vec())), None, "three elements");
    assert_eq!(parse_bst(&pkg(vec![])), None);
    for w in wrong().into_iter().chain([n(0xFFFF_FFFF)]) {
        let mut e = bst();
        e[0] = w.clone();
        assert_eq!(parse_bst(&pkg(e)), None, "{w:?} for the state");
    }
    for not in [n(1), Object::string(b"_BST"), Object::buffer(vec![1; 16]), Object::Uninit] {
        assert_eq!(parse_bst(&not), None, "{not:?}");
    }
    assert_eq!(parse_bst(&nested(8, pkg(bst()))), None, "the package eight deep");
}

#[test]
fn a_bst_number_of_the_wrong_type_is_unknown_and_the_rest_kept() {
    for w in wrong() {
        let mut e = bst();
        e[1] = w.clone();
        let s = parse_bst(&pkg(e)).expect("the state word reads");
        assert_eq!((s.discharging, s.rate), (true, None), "{w:?} for the rate");
        assert_eq!((s.remaining, s.voltage), (Some(30000), Some(11100)));
    }
    let mut long = bst();
    long.push(n(7));
    assert_eq!(parse_bst(&pkg(long)), parse_bst(&pkg(bst())), "a fifth element is not read");
}

#[test]
fn a_bif_too_short_is_refused_and_a_wrong_number_or_text_is_unknown() {
    assert_eq!(parse_bif(&pkg(bif()[..12].to_vec())), None, "twelve elements");
    for w in wrong() {
        let mut e = bif();
        e[1] = w.clone();
        let i = parse_bif(&pkg(e)).expect("the rest reads");
        assert_eq!((i.design_capacity, i.last_full), (None, Some(45000)), "{w:?}");
        let mut e = bif();
        e[9] = w.clone();
        let i = parse_bif(&pkg(e)).expect("the rest reads");
        let text = matches!(w, Object::String(_) | Object::Buffer(_));
        assert_eq!(i.model.is_empty(), !text, "{w:?} for the model");
        assert_eq!(i.oem, b"OEM");
    }
    assert_eq!(parse_bif(&nested(1, pkg(bif()))), None, "the package one deep");
}

#[test]
fn a_bix_of_another_shape_is_refused() {
    assert_eq!(parse_bix(&pkg(bif())), None, "a _BIF's thirteen for a _BIX");
    assert_eq!(parse_bix(&n(0)), None);
    assert_eq!(parse_bix(&nested(8, pkg(vec![]))), None);
}
