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

//! A package holds exactly the elements it declares (exec/data.rs), so a
//! battery's _BIF or _BIX is read only as far as its NumElements: an
//! initializer past the count is not an element, and one the count declares
//! without an initializer is unknown.

use crate::enc::*;
use crate::object::Object;
use crate::power::{parse_bif, parse_bix};
use crate::run::eval;

fn elements(o: &Object) -> Vec<Object> {
    match o {
        Object::Package(p) => p.borrow().clone(),
        other => panic!("not a package: {other:?}"),
    }
}

/// A seeded xorshift: the counts and lengths a run tries.
fn below(state: &mut u64, n: u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state % n
}

fn ints(n: u64) -> Vec<Vec<u8>> {
    (0..n).map(|i| int(100 + i)).collect()
}

#[test]
fn every_package_holds_exactly_its_declared_count() {
    let mut r = 0xDEC1_u64.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for _ in 0..300 {
        let (n, k) = (below(&mut r, 24), below(&mut r, 24));
        let got = elements(&eval(&ret(&package(n as u8, &ints(k))), vec![]).unwrap());
        assert_eq!(got.len() as u64, n, "declared {n}, {k} initializers");
        for (i, e) in got.iter().enumerate() {
            match e {
                Object::Integer(v) => assert!((i as u64) < k && *v == 100 + i as u64, "{i}: {v}"),
                Object::Uninit => assert!(i as u64 >= k, "{i} has an initializer"),
                other => panic!("{i}: {other:?}"),
            }
        }
    }
}

fn bif_elements() -> Vec<Vec<u8>> {
    let ints = [1, 5000, 4500, 1, 11100, 450, 150, 10, 10].map(int);
    let strs = ["BAT-1", "0042", "LION", "NONOS"].map(string);
    [&ints[..], &strs[..]].concat()
}

#[test]
fn a_bif_declared_shorter_than_its_fields_is_refused_whatever_it_lists() {
    for declared in 0..13u8 {
        let o = eval(&ret(&package(declared, &bif_elements())), vec![]).unwrap();
        assert_eq!(parse_bif(&o), None, "declared {declared}");
    }
    let o = eval(&ret(&package(13, &bif_elements())), vec![]).unwrap();
    assert_eq!(parse_bif(&o).map(|i| i.oem), Some(b"NONOS".to_vec()));
}

#[test]
fn a_bif_declared_longer_than_it_lists_reads_the_rest_as_unknown() {
    let o = eval(&ret(&package(13, &bif_elements()[..10])), vec![]).unwrap();
    let i = parse_bif(&o).expect("13 declared");
    assert_eq!((i.design_capacity, &i.model[..]), (Some(5000), &b"BAT-1"[..]));
    assert!(i.serial.is_empty() && i.kind.is_empty() && i.oem.is_empty());
}

#[test]
fn a_bix_reads_no_element_past_its_declared_twenty() {
    let mut e: Vec<Vec<u8>> =
        [0, 1, 50000, 48000, 1, 11400, 5000, 1500, 321, 98000, 0, 0, 0, 0, 10, 10]
            .map(int)
            .to_vec();
    e.extend(["M", "S", "LiP", "O"].map(string));
    let whole = parse_bix(&eval(&ret(&package(20, &e)), vec![]).unwrap()).expect("20 declared");
    e.push(string("past the count"));
    let extra = parse_bix(&eval(&ret(&package(20, &e)), vec![]).unwrap()).expect("still 20");
    assert_eq!(whole, extra);
    assert_eq!(parse_bix(&eval(&ret(&package(19, &e)), vec![]).unwrap()), None);
}
