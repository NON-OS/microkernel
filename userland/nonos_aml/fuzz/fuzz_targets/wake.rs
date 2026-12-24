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

//! The wake sources and the bound that quiets one that never stops. Up to
//! ten devices whose _PRW answers a package of an event and a sleeping
//! state of any width, a GPE block's package for the event, a string, too
//! few elements, no package, or never ends: a device's wake is read only
//! from a package whose event is a 16-bit integer or a block's package and
//! whose state is an 8-bit integer, and the wake events are exactly the
//! 16-bit integers, every _PRW that cannot give one listed as failed and
//! none stopping the rest. Then any sequence of runs, of up to four
//! events, at any pace, each turned off once cut as the event layer does:
//! one is cut only once it ran more than the bound's 200 times within the
//! second before, and always before it runs more than twice that, so a
//! source that fires without end is quieted; one whose
//! method keeps being cut is left off only after three cuts in a row, for
//! a window that doubles from one second to at most 64, and comes back
//! once that window has passed, and only then.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::events::{wake_gpes, Storms, CUTS, FIRST_MS, LAST_MS, RUNS, WINDOW_MS};
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::namespace::{Id, ROOT};
use nonos_aml::object::Object;
use nonos_aml::platform::resolve_text;
use nonos_aml::suspend::read_prw;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[path = "aml_host.rs"]
mod host;
use host::{table, Hostile};

const DEVICES: usize = 10;
const LIMITS: ExecLimits = ExecLimits { steps: 20_000, ..ExecLimits::DEFAULT };

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Num {
    Byte(u8),
    Word(u16),
    Wide,
}

impl Num {
    fn pick(b: &mut Bytes) -> Num {
        match b.byte() % 3 {
            0 => Num::Byte(b.byte()),
            1 => Num::Word(u16::from_le_bytes([b.byte(), b.byte()])),
            _ => Num::Wide,
        }
    }
    fn value(self) -> u64 {
        match self {
            Num::Byte(v) => u64::from(v),
            Num::Word(v) => u64::from(v),
            Num::Wide => 0x1_0000_0001,
        }
    }
    fn aml(self) -> Vec<u8> {
        match self {
            Num::Byte(v) => vec![0x0A, v],
            Num::Word(v) => [&[0x0B][..], &v.to_le_bytes()].concat(),
            Num::Wide => [&[0x0E][..], &0x1_0000_0001u64.to_le_bytes()].concat(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Event {
    Gpe(Num),
    Block,
    Str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prw {
    Pkg(Event, Option<Num>),
    NotPkg,
    Loop,
}

fn pkg(body: &[u8]) -> Vec<u8> {
    let n = body.len();
    let mut out = if n < 63 {
        vec![(n + 1) as u8]
    } else {
        vec![0x40 | ((n + 2) & 15) as u8, ((n + 2) >> 4) as u8]
    };
    out.extend_from_slice(body);
    out
}

fn name(i: usize) -> [u8; 4] {
    [b'W', b'A', b'K', b"0123456789"[i]]
}

fn value(p: Prw) -> Vec<u8> {
    match p {
        Prw::Pkg(e, s) => {
            let ev = match e {
                Event::Gpe(n) => n.aml(),
                Event::Block => [&[0x12][..], &pkg(&[2, 0x0A, 0, 0x0A, 3])].concat(),
                Event::Str => vec![0x0D, b'x', 0],
            };
            let st = s.map_or_else(Vec::new, Num::aml);
            let count = 1 + u8::from(s.is_some());
            [&[0x12][..], &pkg(&[&[count][..], &ev, &st].concat())].concat()
        }
        Prw::NotPkg => vec![0x0A, 7],
        Prw::Loop => Vec::new(),
    }
}

fn device(i: usize, p: Prw) -> Vec<u8> {
    let prw = match p {
        Prw::Loop => {
            let body = [&b"_PRW"[..], &[0], &[0xA2], &pkg(&[0x01])].concat();
            [&[0x14][..], &pkg(&body)].concat()
        }
        p => [&[0x08][..], b"_PRW", &value(p)].concat(),
    };
    [&[0x5B, 0x82][..], &pkg(&[&name(i)[..], &prw].concat())].concat()
}

fn pick(b: &mut Bytes) -> Prw {
    match b.byte() % 8 {
        0 => Prw::NotPkg,
        1 => Prw::Loop,
        k => {
            let e = match k % 3 {
                0 => Event::Block,
                1 if b.byte() & 7 == 0 => Event::Str,
                _ => Event::Gpe(Num::pick(b)),
            };
            let s = (b.byte() & 7 != 0).then(|| Num::pick(b));
            Prw::Pkg(e, s)
        }
    }
}

fn prw_half(b: &mut Bytes) {
    let n = 1 + usize::from(b.byte()) % DEVICES;
    let prws: Vec<Prw> = (0..n).map(|_| pick(b)).collect();
    let bytes: Vec<u8> = prws.iter().enumerate().flat_map(|(i, p)| device(i, *p)).collect();
    let mut aml = Aml::default();
    let mut hw = Hostile { answers: &[], at: 0, clock: 0 };
    let loaded =
        Machine::new(&mut aml, &mut hw, LIMITS).load_table(&mut aml, table(b"DSDT", &bytes));
    assert!(loaded.is_ok(), "a table the target wrote did not load: {loaded:?}");
    let dev = |aml: &Aml, i: usize| {
        resolve_text(&aml.ns, ROOT, &[&b"\\"[..], &name(i)].concat()).expect("defined")
    };
    let devs: Vec<Id> = (0..n).map(|i| dev(&aml, i)).collect();
    let mut eval = |aml: &mut Aml, id: Id, args: Vec<Object>| {
        Machine::new(aml, &mut hw, LIMITS).evaluate(aml, id, args)
    };
    let mut want_gpes = BTreeSet::new();
    let mut want_failed = BTreeSet::new();
    for (p, &d) in prws.iter().zip(&devs) {
        let got = read_prw(&mut aml, &mut eval, d);
        let want = match *p {
            Prw::Pkg(Event::Gpe(e), Some(s)) if e.value() <= 0xFFFF && s.value() <= 0xFF => {
                Some((Some(e.value() as u16), s.value() as u8))
            }
            Prw::Pkg(Event::Block, Some(s)) if s.value() <= 0xFF => Some((None, s.value() as u8)),
            _ => None,
        };
        assert_eq!(got.map(|r| (r.gpe, r.deepest)), want, "_PRW {p:?}");
        let prw = aml.ns.child(d, *b"_PRW").unwrap();
        match *p {
            Prw::Pkg(Event::Gpe(e), _) if e.value() <= 0xFFFF => {
                want_gpes.insert(e.value() as u16);
            }
            Prw::Pkg(Event::Block, _) => {}
            _ => {
                want_failed.insert(prw);
            }
        }
    }
    let mut eval0 = |aml: &mut Aml, id: Id| eval(aml, id, Vec::new());
    let (gpes, failed) = wake_gpes(&mut aml, &mut eval0);
    assert_eq!(gpes, want_gpes, "the wake events are the 16-bit integers");
    let failed: BTreeSet<Id> = failed.iter().map(|f| f.0).collect();
    assert_eq!(failed, want_failed, "every _PRW that gives no event is listed, none more");
}

fn storm_half(b: &mut Bytes) {
    let mut s = Storms::default();
    let mut now = 0u64;
    let mut hits: BTreeMap<u16, VecDeque<u64>> = BTreeMap::new();
    // A cut event is turned off and runs no more (`Events::on_sci`).
    let mut quieted = BTreeSet::new();
    let (mut cuts, mut window, mut off) =
        (BTreeMap::<u16, u8>::new(), BTreeMap::<u16, u64>::new(), BTreeMap::<u16, u64>::new());
    for _ in 0..2000 {
        let op = b.byte();
        if op == 0 && b.0.is_empty() {
            break;
        }
        now += match op >> 6 {
            0 => 0,
            1 => u64::from(op & 7),
            2 => u64::from(op & 63) * 10,
            _ => u64::from(op & 63) * 1000,
        };
        let key = u16::from(op & 3);
        if op & 0x20 == 0 {
            // A burst: up to 256 runs at once, as a source that will not stop.
            let burst = if op & 0x10 != 0 { 1 + usize::from(b.byte()) } else { 1 };
            for _ in 0..burst {
                if quieted.contains(&key) {
                    break;
                }
                let cut = s.hit(key, now);
                let h = hits.entry(key).or_default();
                h.push_back(now);
                while h.front().is_some_and(|t| now - t >= WINDOW_MS) {
                    h.pop_front();
                }
                let recent = h.len() as u32;
                assert!(!cut || recent > RUNS, "cut on {recent} hits in the last second");
                assert!(cut || recent <= 2 * RUNS, "{recent} hits in a second and not cut");
                if cut {
                    quieted.insert(key);
                }
            }
            continue;
        }
        let (finished, was_cut) = (op & 0x10 != 0, op & 0x08 != 0);
        let got = s.after_run(key, finished, was_cut, now);
        let want = if finished {
            cuts.remove(&key);
            window.remove(&key);
            None
        } else if !was_cut {
            None
        } else {
            let c = cuts.entry(key).or_insert(0);
            *c = c.saturating_add(1);
            (*c >= CUTS).then(|| {
                let w = window.get(&key).map_or(FIRST_MS, |w| (w * 2).min(LAST_MS));
                window.insert(key, w);
                off.insert(key, now + w);
                w
            })
        };
        assert_eq!(got, want, "after a run of {key}: finished {finished}, cut {was_cut}");
        assert!(got.is_none_or(|w| (FIRST_MS..=LAST_MS).contains(&w)));
        let mut due = s.due(now);
        due.sort_unstable();
        let back: Vec<u16> = off.iter().filter(|(_, t)| **t <= now).map(|(k, _)| *k).collect();
        back.iter().for_each(|k| _ = off.remove(k));
        assert_eq!(due, back, "back exactly when its window has passed");
    }
}

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes(data);
    match b.byte() & 1 {
        0 => prw_half(&mut b),
        _ => storm_half(&mut b),
    }
});
