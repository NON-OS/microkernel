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

//! Any answer firmware gives an output's _BCL and an adapter's _DOD, and
//! every brightness notice and level asked: a package of up to 64 elements,
//! integers of any width, strings, buffers or packages, or no package. No
//! reader panics. _BCL's levels are the integers past its first two that
//! are percentages, at most 100, ascending and each once, and no levels
//! read as nothing; its AC and battery levels are its first two elements
//! when they are percentages. _DOD keeps every integer that fits 32 bits,
//! in order. A key's notice is one of the four it names. From any level
//! now, known or not, a step lands on a level the output has: up on the
//! next above, else the top; down on the next below, else the bottom; zero
//! on the bottom; cycle on the next above, else the bottom. Any percentage
//! asked is taken to the level nearest it, the lower on a tie.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::object::Object;
use nonos_aml::video::{change_of, nearest, parse_bcl, parse_dod, step, Change};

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
}

fn integer(b: &mut Bytes) -> u64 {
    match b.byte() % 6 {
        0 => u64::from(b.byte() % 102),
        1 => u64::from(b.byte()),
        2 => 0xFFFF_FFFF,
        3 => 1 << 32,
        4 => u64::MAX,
        _ => u64::from_le_bytes(b.take(8).try_into().unwrap()),
    }
}

fn element(b: &mut Bytes) -> Object {
    match b.byte() % 8 {
        0..=4 => Object::Integer(integer(b)),
        5 => {
            let n = usize::from(b.byte() % 9);
            Object::string(&b.take(n))
        }
        6 => Object::buffer(b.take(4)),
        _ => Object::package(vec![Object::Integer(integer(b))]),
    }
}

fn answer(b: &mut Bytes) -> Object {
    match b.byte() % 8 {
        0 => Object::Integer(integer(b)),
        1 => Object::buffer(b.take(8)),
        _ => {
            let n = usize::from(b.byte() % 65);
            Object::package((0..n).map(|_| element(b)).collect())
        }
    }
}

fn elements(o: &Object) -> Vec<Object> {
    match o {
        Object::Package(p) => p.borrow().clone(),
        _ => Vec::new(),
    }
}

fn pct(o: &Object) -> Option<u8> {
    match o {
        Object::Integer(v) if *v <= 100 => Some(*v as u8),
        _ => None,
    }
}

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes(data);
    let (bcl, dod) = (answer(&mut b), answer(&mut b));

    let e = elements(&dod);
    let ids: Vec<u32> = e
        .iter()
        .filter_map(|o| match o {
            Object::Integer(v) => u32::try_from(*v).ok(),
            _ => None,
        })
        .collect();
    assert_eq!(parse_dod(&dod), ids, "_DOD keeps every 32-bit integer, in order");

    for v in 0..=255u8 {
        let want = match v {
            0x85 => Some(Change::Cycle),
            0x86 => Some(Change::Up),
            0x87 => Some(Change::Down),
            0x88 => Some(Change::Zero),
            _ => None,
        };
        assert_eq!(change_of(v), want, "notice {v:#x}");
    }

    let e = elements(&bcl);
    let mut want: Vec<u8> = e.iter().skip(2).filter_map(pct).collect();
    want.sort_unstable();
    want.dedup();
    let Some(l) = parse_bcl(&bcl) else {
        assert!(want.is_empty(), "levels firmware gave were not read");
        return;
    };
    assert_eq!(l.steps, want, "the levels, ascending, each once, at most 100");
    assert_eq!((l.on_ac, l.on_battery), (e.first().and_then(pct), e.get(1).and_then(pct)));
    let (bottom, top) = (l.steps[0], *l.steps.last().unwrap());

    let current = match b.byte() % 3 {
        0 => None,
        _ => Some(b.byte()),
    };
    for c in [Change::Up, Change::Down, Change::Zero, Change::Cycle] {
        let got = step(&l, current, c);
        assert!(l.steps.contains(&got), "{c:?} from {current:?} to {got}, not a level");
        let cur = current.or(l.on_ac).unwrap_or(top);
        let above = l.steps.iter().copied().filter(|s| *s > cur).min();
        let below = l.steps.iter().copied().filter(|s| *s < cur).max();
        let want = match c {
            Change::Up => above.unwrap_or(top),
            Change::Down => below.unwrap_or(bottom),
            Change::Zero => bottom,
            Change::Cycle => above.unwrap_or(bottom),
        };
        assert_eq!(got, want, "{c:?} from {cur}");
    }
    for p in 0..=255u8 {
        let got = nearest(&l, p);
        assert!(l.steps.contains(&got), "{p}% to {got}, not a level");
        let d = got.abs_diff(p);
        assert!(l.steps.iter().all(|s| s.abs_diff(p) > d || (s.abs_diff(p) == d && *s >= got)));
    }
});
