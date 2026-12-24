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

//! Processor packages of the wrong shape, each refused as its reader says:
//! a count short or long, an element of the wrong type, a package nested
//! where a number or a register belongs, or no package at all. _PSS and
//! _TSS stop at the first bad state, _PPC and _TPC counting by position;
//! _CST leaves a bad state out and keeps the rest; _TSD and _PCT are read
//! whole or not at all. The fuzz target cpu_states holds all of it against
//! a model; these are the cases by name.

use crate::cpu::*;
use crate::object::Object;

fn n(v: u64) -> Object {
    Object::Integer(v)
}

fn pkg(e: Vec<Object>) -> Object {
    Object::package(e)
}

/// `inner` wrapped in `depth` packages.
fn nested(depth: usize, inner: Object) -> Object {
    (0..depth).fold(inner, |o, _| pkg(vec![o]))
}

/// A whole Generic Register descriptor for system I/O at `port`.
fn reg(port: u64) -> Object {
    let mut d = vec![0x82, 12, 0, 1, 8, 0, 1];
    d.extend(port.to_le_bytes());
    d.extend([0x79, 0]);
    Object::buffer(d)
}

fn pstate(mhz: u64) -> Object {
    pkg([mhz, 1000, 10, 10, 0x1A, 0x1A].map(n).to_vec())
}

/// The states read, by their MHz.
fn mhz(o: &Object) -> Vec<u32> {
    parse_pss(o).iter().map(|p| p.mhz).collect()
}

#[test]
fn a_pss_state_short_of_six_stops_the_states_and_a_longer_one_reads_its_six() {
    let short = pkg([1500, 1000, 10, 10, 0x1A].map(n).to_vec());
    assert_eq!(mhz(&pkg(vec![pstate(2000), short, pstate(1000)])), [2000]);
    let long = pkg([1500, 1000, 10, 10, 0x1A, 0x1A, 99].map(n).to_vec());
    assert_eq!(mhz(&pkg(vec![pstate(2000), long, pstate(1000)])), [2000, 1500, 1000]);
    assert!(parse_pss(&pkg(vec![pkg(vec![])])).is_empty(), "an empty state");
}

#[test]
fn a_pss_number_of_the_wrong_type_or_width_stops_the_states_there() {
    let wrong = [
        Object::string(b"2000"),
        Object::buffer(vec![0xD0, 0x07]),
        pkg(vec![n(1500)]),
        Object::Uninit,
        n(1 << 32),
    ];
    for w in wrong {
        let mut e = [1500, 1000, 10, 10, 0x1A, 0x1A].map(n).to_vec();
        e[0] = w.clone();
        let pss = pkg(vec![pstate(2000), pkg(e), pstate(1000)]);
        assert_eq!(mhz(&pss), [2000], "{w:?} in place of the MHz");
    }
}

#[test]
fn a_pss_nested_deep_or_no_package_reads_no_state() {
    assert!(mhz(&pkg(vec![nested(8, pstate(2000))])).is_empty(), "a state eight deep");
    assert_eq!(mhz(&pkg(vec![pstate(2000), nested(1, pstate(1000))])), [2000]);
    for not in [n(5), Object::string(b"_PSS"), Object::buffer(vec![1; 24]), Object::Uninit] {
        assert!(parse_pss(&not).is_empty(), "{not:?}");
    }
    let many: Vec<Object> = (0..40).map(|i| pstate(3000 - i)).collect();
    assert_eq!(parse_pss(&pkg(many)).len(), MAX_PSTATES);
}

fn cstate(port: u64, kind: u64) -> Object {
    pkg(vec![reg(port), n(kind), n(50), n(500)])
}

/// The states read, by their register's port.
fn ports(o: &Object) -> Vec<u64> {
    parse_cst(o).iter().map(|c| c.register.address).collect()
}

#[test]
fn a_cst_count_reads_no_more_states_than_it_claims_or_holds() {
    let three = || vec![cstate(0x414, 1), cstate(0x415, 2), cstate(0x416, 3)];
    assert_eq!(ports(&pkg([vec![n(2)], three()].concat())), [0x414, 0x415], "fewer claimed");
    assert_eq!(ports(&pkg([vec![n(9)], three()].concat())), [0x414, 0x415, 0x416]);
    assert_eq!(ports(&pkg([vec![n(u64::MAX)], three()].concat())).len(), 3);
    for count in [Object::string(b"3"), pkg(vec![n(3)]), Object::Uninit] {
        let cst = pkg([vec![count.clone()], three()].concat());
        assert!(parse_cst(&cst).is_empty(), "a count of {count:?}");
    }
}

#[test]
fn a_bad_cst_state_is_left_out_and_the_others_kept() {
    let mut cut = vec![0x82, 12, 0, 1, 8, 0, 1];
    cut.extend([0x15, 0x04]);
    let bad = [
        pkg(vec![Object::buffer(cut), n(2), n(50), n(500)]),
        pkg(vec![n(0x415), n(2), n(50), n(500)]),
        pkg(vec![reg(0x415), Object::string(b"2"), n(50), n(500)]),
        pkg(vec![reg(0x415), n(2), n(50)]),
        pkg(vec![reg(0x415), n(2), pkg(vec![n(50)]), n(500)]),
        cstate(0x415, 0),
        cstate(0x415, 4),
        nested(8, cstate(0x415, 2)),
    ];
    for b in bad {
        let cst = pkg(vec![n(3), cstate(0x414, 1), b.clone(), cstate(0x416, 3)]);
        assert_eq!(ports(&cst), [0x414, 0x416], "{b:?} left out");
    }
}

fn tstate(percent: u64) -> Object {
    pkg([percent, 1000, 10, 0, 0].map(n).to_vec())
}

#[test]
fn tss_stops_at_a_bad_state_a_rising_one_or_a_percentage_out_of_range() {
    let pct = |o: &Object| parse_tss(o).iter().map(|t| t.percent).collect::<Vec<_>>();
    assert_eq!(pct(&pkg(vec![tstate(100), tstate(75), tstate(80), tstate(50)])), [100, 75]);
    assert_eq!(pct(&pkg(vec![tstate(100), tstate(0), tstate(50)])), [100]);
    assert!(pct(&pkg(vec![tstate(101)])).is_empty());
    let short = pkg([50, 1000, 10, 0].map(n).to_vec());
    assert_eq!(pct(&pkg(vec![tstate(100), short, tstate(25)])), [100]);
    assert_eq!(pct(&pkg(vec![tstate(100), nested(3, tstate(50))])), [100]);
}

#[test]
fn tsd_and_pct_are_read_whole_or_not_at_all() {
    let tsd = |e: Vec<u64>| parse_tsd(&pkg(vec![pkg(e.into_iter().map(n).collect())]));
    assert_eq!(tsd(vec![5, 0, 1, 0xFC, 4]).map(|d| d.processors), Some(4));
    assert_eq!(tsd(vec![4, 0, 1, 0xFC, 4]), None, "a count of four");
    assert_eq!(tsd(vec![5, 0, 1, 0xFC]), None, "four numbers");
    assert_eq!(tsd(vec![5, 0, 1 << 32, 0xFC, 4]), None, "a domain past 32 bits");
    assert_eq!(parse_tsd(&pkg(vec![nested(2, n(5))])), None);
    assert_eq!(parse_tsd(&n(5)), None);
    assert!(parse_pct(&pkg(vec![reg(0x199), reg(0x198)])).is_some());
    assert_eq!(parse_pct(&pkg(vec![reg(0x199)])), None, "one register");
    assert_eq!(parse_pct(&pkg(vec![reg(0x199), n(0x198)])), None, "a number for a register");
    assert_eq!(parse_pct(&pkg(vec![reg(0x199), nested(1, reg(0x198))])), None);
}
