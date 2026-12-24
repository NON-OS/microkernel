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

//! Any answer firmware gives a processor's _PSS, _CST, _TSS, _TSD and _PCT:
//! a package of up to 40 entries shaped nearly as each method's are, with
//! an entry's count short or long, an element of the wrong type, a register
//! descriptor cut, mislabelled or claiming more than its buffer, a package
//! nested up to eight deep where a number belongs, or no package at all.
//! No reader panics, and each reads what a model written here reads:
//! _PSS and _TSS every state up to the first malformed one (and _TSS's
//! percentages from 1 to 100, never rising), never more than their bounds;
//! _CST the states its count claims, at most eight, those malformed or of
//! no known type left out; _TSD five numbers, the first saying five; _PCT
//! two whole register descriptors. A number is read only when it fits 32
//! bits; _PPC's index is always a state there is, or 0 with none.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::cpu::{
    parse_cst, parse_pct, parse_pss, parse_tsd, parse_tss, ppc_index, CState, Domain, PState, Pct,
    Register, TState, MAX_CSTATES, MAX_PSTATES, MAX_TSTATES,
};
use nonos_aml::object::Object;

const DEEPEST: u8 = 8;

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

/// A number near the edges firmware lies at, a small one, or any.
fn number(b: &mut Bytes) -> u64 {
    match b.byte() % 8 {
        0 => 0xFFFF_FFFF,
        1 => 1 << 32,
        2 => u64::MAX,
        3 | 4 => u64::from(b.byte() % 6),
        5 => u64::from(b.byte() % 128),
        _ => b.wide(),
    }
}

/// A Generic Register descriptor, whole or broken one way.
fn register(b: &mut Bytes) -> Object {
    let mut d = vec![0x82, 12, 0, b.byte(), b.byte(), b.byte(), b.byte()];
    d.extend(b.wide().to_le_bytes());
    d.extend([0x79, 0]);
    match b.byte() % 8 {
        0 => d[1] = b.byte() % 16,
        1 => d.truncate(usize::from(b.byte() % 18)),
        2 => d[0] = 0x86,
        3 => d[1] = 0xFF,
        _ => {}
    }
    Object::buffer(d)
}

/// Anything at all, nested up to `DEEPEST`.
fn anything(b: &mut Bytes, depth: u8) -> Object {
    match b.byte() % 6 {
        0 => Object::Integer(number(b)),
        1 => {
            let n = usize::from(b.byte() % 9);
            Object::string(&b.take(n))
        }
        2 => register(b),
        3 if depth < DEEPEST => {
            let n = usize::from(b.byte() % 7);
            Object::package((0..n).map(|_| anything(b, depth + 1)).collect())
        }
        _ => Object::Uninit,
    }
}

/// What belongs at a place, or most often so; otherwise anything.
fn slot(b: &mut Bytes, reg: bool, depth: u8) -> Object {
    match (b.byte() % 8, reg) {
        (0, _) => anything(b, depth),
        (_, true) => register(b),
        (_, false) => Object::Integer(number(b)),
    }
}

/// One entry of `n` elements, `regs` of them registers, with its count
/// short or long now and then.
fn entry(b: &mut Bytes, n: usize, regs: &[usize], depth: u8) -> Object {
    let len = match b.byte() % 8 {
        0 => usize::from(b.byte()) % n,
        1 => n + 1 + usize::from(b.byte() % 3),
        _ => n,
    };
    Object::package((0..len).map(|i| slot(b, regs.contains(&i), depth + 1)).collect())
}

/// A method's answer: entries shaped as its own, or anything.
fn answer(b: &mut Bytes, n: usize, regs: &[usize], counted: bool) -> Object {
    if b.byte() % 16 == 0 {
        return anything(b, 0);
    }
    let count = usize::from(b.byte() % 41);
    let mut e = Vec::new();
    if counted {
        e.push(slot(b, false, 1));
    }
    e.extend((0..count).map(|_| match b.byte() % 16 {
        0 => anything(b, 1),
        _ => entry(b, n, regs, 1),
    }));
    Object::package(e)
}

fn elements(o: &Object) -> Option<Vec<Object>> {
    match o {
        Object::Package(p) => Some(p.borrow().clone()),
        _ => None,
    }
}

fn word(e: &[Object], i: usize) -> Option<u32> {
    match e.get(i) {
        Some(Object::Integer(v)) if *v <= u64::from(u32::MAX) => Some(*v as u32),
        _ => None,
    }
}

fn words<const N: usize>(o: &Object) -> Option<[u32; N]> {
    let e = elements(o)?;
    let mut out = [0; N];
    for (i, w) in out.iter_mut().enumerate() {
        *w = word(&e, i)?;
    }
    Some(out)
}

fn model_register(o: Option<&Object>) -> Option<Register> {
    let Some(Object::Buffer(d)) = o else { return None };
    let d = d.borrow();
    let len = usize::from(u16::from_le_bytes([*d.get(1)?, *d.get(2)?]));
    if d[0] != 0x82 || len < 12 || d.len() < 3 + len {
        return None;
    }
    let address = u64::from_le_bytes(d[7..15].try_into().unwrap());
    Some(Register { space: d[3], width: d[4], offset: d[5], access: d[6], address })
}

fn model_pss(o: &Object) -> Vec<PState> {
    let state = |o: &Object| {
        let [mhz, milliwatts, latency_us, bus_master_latency_us, control, status] = words(o)?;
        Some(PState { mhz, milliwatts, latency_us, bus_master_latency_us, control, status })
    };
    let e = elements(o).unwrap_or_default();
    e.iter().take(MAX_PSTATES).map_while(state).collect()
}

fn model_cst(o: &Object) -> Vec<CState> {
    let Some(e) = elements(o) else { return Vec::new() };
    let Some(Object::Integer(n)) = e.first() else { return Vec::new() };
    let n = usize::try_from(*n).unwrap_or(usize::MAX).min(MAX_CSTATES);
    let state = |o: &Object| {
        let s = elements(o)?;
        let kind = word(&s, 1).filter(|k| (1..=3).contains(k))? as u8;
        let register = model_register(s.first())?;
        Some(CState { register, kind, latency_us: word(&s, 2)?, milliwatts: word(&s, 3)? })
    };
    e.iter().skip(1).take(n).filter_map(state).collect()
}

fn model_tss(o: &Object) -> Vec<TState> {
    let mut out: Vec<TState> = Vec::new();
    for s in elements(o).unwrap_or_default().iter().take(MAX_TSTATES) {
        let Some([percent, milliwatts, latency_us, control, status]) = words(s) else { break };
        let last = out.last().map_or(100, |t| t.percent);
        if percent < 1 || percent > last {
            break;
        }
        out.push(TState { percent, milliwatts, latency_us, control, status });
    }
    out
}

fn model_tsd(o: &Object) -> Option<Domain> {
    let e = elements(o)?;
    let [count, _, domain, coordination, processors] = words(e.first()?)?;
    (count == 5).then_some(Domain { domain, coordination, processors })
}

fn model_pct(o: &Object) -> Option<Pct> {
    let e = elements(o)?;
    Some(Pct { control: model_register(e.first())?, status: model_register(e.get(1))? })
}

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes(data);
    let pss = answer(&mut b, 6, &[], false);
    let states = parse_pss(&pss);
    assert_eq!(states, model_pss(&pss), "_PSS");
    assert!(states.len() <= MAX_PSTATES);
    let ppc = number(&mut b);
    let i = ppc_index(ppc, states.len());
    assert!(i < states.len().max(1), "_PPC past the states");
    assert_eq!(i, usize::try_from(ppc).unwrap_or(usize::MAX).min(states.len().saturating_sub(1)));

    let cst = answer(&mut b, 4, &[0], true);
    let idle = parse_cst(&cst);
    assert_eq!(idle, model_cst(&cst), "_CST");
    assert!(idle.len() <= MAX_CSTATES && idle.iter().all(|c| (1..=3).contains(&c.kind)));

    let tss = answer(&mut b, 5, &[], false);
    let throttle = parse_tss(&tss);
    assert_eq!(throttle, model_tss(&tss), "_TSS");
    assert!(throttle.windows(2).all(|w| w[1].percent <= w[0].percent));

    let tsd = answer(&mut b, 5, &[], false);
    assert_eq!(parse_tsd(&tsd), model_tsd(&tsd), "_TSD");
    let pct = answer(&mut b, 1, &[0], false);
    let pct = match b.byte() % 2 {
        0 => Object::package(vec![register(&mut b), register(&mut b)]),
        _ => pct,
    };
    assert_eq!(parse_pct(&pct), model_pct(&pct), "_PCT");
});
