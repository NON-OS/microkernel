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

//! Any answer firmware gives a battery's _BIX, _BIF and _BST: a package of
//! up to 32 elements, each an integer of any width, a string or buffer of
//! up to 128 bytes, a package or nothing, or no package at all. No reader
//! panics. A field is read only from an integer that fits 32 bits and is
//! not 0xFFFFFFFF, the unknown value; a string up to its NUL and never
//! past 64 bytes. A package too short, or a _BST whose state word is
//! unknown, reads as nothing. A _BST never says charging and discharging
//! at once: firmware that does is a contradiction, kept as such, and its
//! direction counted as may-discharge; the state bits past the four defined
//! are kept apart and never set a defined one. The charge read from them is
//! never past 100 percent, the full capacity never zero, and the time left
//! and the energy never overflow. A capacity, level, remaining charge or
//! rate past `MOST`, a negative rate given as a 32-bit number among them,
//! is a value no battery has: the time left is not given from it, and one
//! is given only from values that are all at or under it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::object::Object;
use nonos_aml::power::{
    full, full_energy, impossible_info, impossible_status, minutes_left, parse_bif, parse_bix,
    parse_bst, percent, BatteryInfo, BatteryStatus, MOST,
};

/// Bytes taken from the front of the input, zeros once it runs out.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
    fn take(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.byte()).collect()
    }
    fn wide(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().unwrap())
    }
}

/// An integer near the edges firmware lies at, or any.
fn integer(b: &mut Bytes) -> u64 {
    match b.byte() % 12 {
        0 => 0xFFFF_FFFF,
        1 => 0xFFFF_FFFE,
        2 => u64::MAX,
        3 => 1 << 32,
        4 => 0,
        5 => u64::from(b.byte()),
        6 => u64::from(MOST),
        7 => u64::from(MOST) + 1,
        8 => u64::from(MOST - u32::from(b.byte())),
        9 => u64::from((-i32::from(u16::from_le_bytes([b.byte(), b.byte()]))) as u32),
        10 => u64::from(u16::from_le_bytes([b.byte(), b.byte()])),
        _ => b.wide(),
    }
}

fn element(b: &mut Bytes, depth: u8) -> Object {
    match b.byte() % 6 {
        0 | 1 => Object::Integer(integer(b)),
        2 => {
            let n = usize::from(b.byte() % 129);
            Object::string(&b.take(n))
        }
        3 => {
            let n = usize::from(b.byte() % 129);
            Object::buffer(b.take(n))
        }
        4 if depth < 2 => package(b, depth + 1),
        _ => Object::Uninit,
    }
}

fn package(b: &mut Bytes, depth: u8) -> Object {
    let n = usize::from(b.byte() % 33);
    let e: Vec<Object> = (0..n).map(|_| element(b, depth)).collect();
    Object::package(e)
}

fn answer(b: &mut Bytes) -> Object {
    match b.byte() % 8 {
        0 => Object::Integer(integer(b)),
        1 => Object::buffer(b.take(8)),
        _ => package(b, 0),
    }
}

fn elements(o: &Object) -> Vec<Object> {
    match o {
        Object::Package(p) => p.borrow().clone(),
        _ => Vec::new(),
    }
}

/// What a field must read: a 32-bit integer that is not the unknown value.
fn want(e: &[Object], i: usize) -> Option<u32> {
    match e.get(i) {
        Some(Object::Integer(v)) if *v < 0xFFFF_FFFF => Some(*v as u32),
        _ => None,
    }
}

fn past(v: Option<u32>) -> bool {
    v.is_some_and(|v| v > MOST)
}

/// The refusal of a value no battery has, against the fields themselves.
fn range_ok(i: &BatteryInfo, s: &BatteryStatus) {
    let bad_info = [i.design_capacity, i.last_full, i.warning, i.low].into_iter().any(past);
    let bad_status = past(s.rate) || past(s.remaining);
    assert_eq!((impossible_info(i), impossible_status(s)), (bad_info, bad_status));
    let m = minutes_left(i, s);
    if bad_info || bad_status {
        assert_eq!(m, None, "a time left from a value no battery has");
    } else if m.is_some() {
        assert!(s.rate.is_some_and(|r| r > 0) && s.remaining.is_some());
        assert!(s.charging != s.discharging, "a time left with no one direction");
    }
}

fn text_ok(t: &[u8]) {
    assert!(t.len() <= 64 && !t.contains(&0), "a string of {} bytes", t.len());
}

fn info_ok(i: &BatteryInfo, e: &[Object], first: usize) {
    let f = |k: usize| want(e, first + k);
    assert_eq!(i.milliamp, f(0) == Some(1));
    let got = [i.design_capacity, i.last_full, i.design_voltage, i.warning, i.low];
    assert_eq!(got, [f(1), f(2), f(4), f(5), f(6)], "the integers firmware gave");
    assert_eq!(i.rechargeable, f(3) == Some(1));
    for t in [&i.model, &i.serial, &i.kind, &i.oem] {
        text_ok(t);
    }
    if let Some(c) = full(i) {
        assert!(c > 0, "a full capacity of zero");
    }
    assert_eq!(full_energy(i).is_some(), full(i).is_some());
    assert!(full_energy(i).is_none_or(|e| e >= 1));
}

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes(data);
    let (bix, bif, bst) = (answer(&mut b), answer(&mut b), answer(&mut b));

    let e = elements(&bix);
    let got = parse_bix(&bix);
    assert_eq!(got.is_some(), matches!(bix, Object::Package(_)) && e.len() >= 20);
    if let Some(i) = &got {
        info_ok(i, &e, 1);
        assert_eq!(i.cycle_count, want(&e, 8));
    }
    let e = elements(&bif);
    let info = parse_bif(&bif);
    assert_eq!(info.is_some(), matches!(bif, Object::Package(_)) && e.len() >= 13);
    if let Some(i) = &info {
        info_ok(i, &e, 0);
        assert_eq!(i.cycle_count, None);
    }

    let e = elements(&bst);
    let st = parse_bst(&bst);
    let word = want(&e, 0);
    let read = matches!(bst, Object::Package(_)) && e.len() >= 4 && word.is_some();
    assert_eq!(st.is_some(), read, "a _BST read only whole, with its state word");
    let Some(s) = st else { return };
    let w = word.unwrap();
    assert!(!(s.charging && s.discharging), "charging and discharging at once");
    assert_eq!(s.contradicts, w & 3 == 3);
    assert_eq!((s.discharging, s.charging), (w & 3 == 1, w & 3 == 2));
    assert_eq!(s.critical, w & 4 != 0);
    assert_eq!((s.reserved, s.reserved & 0xF), (w & !0xF, 0));
    assert_eq!(s.may_discharge(), w & 1 != 0, "a contradiction may discharge");
    assert_eq!([s.rate, s.remaining, s.voltage], [want(&e, 1), want(&e, 2), want(&e, 3)]);
    for i in got.iter().chain(info.iter()) {
        assert!(percent(i, &s).is_none_or(|p| p <= 100), "past 100 percent");
        range_ok(i, &s);
    }
});
