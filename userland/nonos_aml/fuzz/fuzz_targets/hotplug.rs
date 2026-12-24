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

//! The hot-plug notify path over firmware the input writes: a tree of up to
//! twelve devices, each with any of `_ADR`, `_STA`, `_EJ0`, `_LCK`, `_RMV`,
//! `_DCK` and `_EJD`, every method answering an integer, a string or a
//! package, or never ending. Every Notify value is read: a check is one of
//! bus, device, device light or eject, and only a bus or device check
//! looks below. A check covers the notified device first, then devices
//! below it only, each once and after its parent, never more than 256; a
//! device check light or an eject covers the device alone. Walked under a
//! clock the input moves, a check looks at its devices in that order, the
//! notified one always, and stops at the first read at or past its time
//! limit. `_STA`, `_EJ0`, `_LCK`, `_RMV`, `_DCK` and `_EJD` are read as
//! firmware answered: a fault or an answer of the wrong kind leaves a
//! device as it was, not present, not absent. Then the firmware half of an
//! eject runs with each step failing or not as the input says: nothing
//! runs for a device that is neither ejectable nor removable, an unlock
//! comes first and is undone when a later step fails, the undock comes
//! before `_EJ0`, `_EJ0` runs at most once and never for a device let go
//! for the user to take out.
//! Nothing may panic, and the interpreter's step budget (smaller here than
//! the service's, so a method that never ends is cut sooner) ends every
//! evaluation.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::hotplug::{
    bounded, check, dependents, dock, eject, ejectable, is_dock, lock, lockable, present, release,
    removable, targets, Check, EjectError, Has, Released, Steps, Stopped, CHECK_LIMIT_MS,
};
use nonos_aml::load::Aml;
use nonos_aml::namespace::{Id, Kind, ROOT};
use nonos_aml::object::Object;
use nonos_aml::platform::resolve_text;

#[path = "aml_host.rs"]
mod host;
use host::{table, Hostile};

const DEVICES: usize = 12;
const LIMITS: ExecLimits = ExecLimits { steps: 20_000, ..ExecLimits::DEFAULT };

/// Bytes taken from the front of the input, zeros once it runs out.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
}

/// How a method answers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Int(u8),
    Loop,
    Str,
    Pkg(u8),
}

impl Answer {
    fn pick(b: &mut Bytes) -> Answer {
        match b.byte() % 4 {
            0 => Answer::Int(b.byte() % 4),
            1 => Answer::Loop,
            2 => Answer::Str,
            _ => Answer::Pkg(b.byte()),
        }
    }
    fn int(self) -> Option<u64> {
        match self {
            Answer::Int(v) => Some(u64::from(v)),
            _ => None,
        }
    }
}

#[derive(Clone, Default)]
struct Dev {
    parent: Option<usize>,
    adr: bool,
    sta: Option<Answer>,
    ej0: Option<Answer>,
    lck: Option<Answer>,
    rmv: Option<Answer>,
    dck: Option<Answer>,
    ejd: Option<usize>,
}

fn name(i: usize) -> [u8; 4] {
    let h = b"0123456789ABCDEF";
    [b'D', h[i >> 8 & 15], h[i >> 4 & 15], h[i & 15]]
}

fn path(devs: &[Dev], i: usize) -> Vec<u8> {
    let mut chain = vec![i];
    while let Some(p) = devs[*chain.last().unwrap()].parent {
        chain.push(p);
    }
    let mut out = b"\\".to_vec();
    for (k, d) in chain.iter().rev().enumerate() {
        if k != 0 {
            out.push(b'.');
        }
        out.extend_from_slice(&name(*d));
    }
    out
}

/// A package length and what it covers.
fn pkg(body: &[u8]) -> Vec<u8> {
    let n = body.len();
    let mut out = if n < 63 {
        vec![(n + 1) as u8]
    } else if n + 2 < 1 << 12 {
        let l = n + 2;
        vec![0x40 | (l & 15) as u8, (l >> 4) as u8]
    } else {
        let l = n + 3;
        vec![0x80 | (l & 15) as u8, (l >> 4) as u8, (l >> 12) as u8]
    };
    out.extend_from_slice(body);
    out
}

fn term(a: Answer) -> Vec<u8> {
    match a {
        Answer::Int(v) => vec![0xA4, 0x0A, v],
        Answer::Loop => [&[0xA2][..], &pkg(&[0x01])].concat(),
        Answer::Str => vec![0xA4, 0x0D, b'x', 0],
        Answer::Pkg(v) => [&[0xA4, 0x12][..], &pkg(&[1, 0x0A, v])].concat(),
    }
}

fn method(seg: &[u8; 4], args: u8, a: Answer) -> Vec<u8> {
    let body = [&seg[..], &[args], &term(a)].concat();
    [&[0x14][..], &pkg(&body)].concat()
}

fn device(devs: &[Dev], i: usize) -> Vec<u8> {
    let d = &devs[i];
    let mut body = name(i).to_vec();
    if d.adr {
        body.extend_from_slice(&[0x08, b'_', b'A', b'D', b'R', 0x0A, i as u8]);
    }
    let methods = [(b"_STA", 0, d.sta), (b"_EJ0", 1, d.ej0), (b"_LCK", 1, d.lck)];
    let more = [(b"_RMV", 0, d.rmv), (b"_DCK", 1, d.dck)];
    for (seg, args, a) in methods.into_iter().chain(more) {
        if let Some(a) = a {
            body.extend(method(seg, args, a));
        }
    }
    if let Some(j) = d.ejd {
        body.extend_from_slice(&[0x08, b'_', b'E', b'J', b'D', 0x0D]);
        body.extend(path(devs, j));
        body.push(0);
    }
    for k in (0..devs.len()).filter(|k| devs[*k].parent == Some(i)) {
        body.extend(device(devs, k));
    }
    [&[0x5B, 0x82][..], &pkg(&body)].concat()
}

fn devices(b: &mut Bytes) -> Vec<Dev> {
    let n = 1 + usize::from(b.byte()) % DEVICES;
    let mut devs: Vec<Dev> = Vec::with_capacity(n);
    for i in 0..n {
        let parent = match usize::from(b.byte()) % (i + 1) {
            0 => None,
            p => Some(p - 1),
        };
        let has = b.byte();
        let mut on = |bit: u8| (has >> bit & 1 != 0).then(|| Answer::pick(b));
        let (sta, ej0, lck, rmv, dck) = (on(1), on(2), on(3), on(4), on(5));
        let ejd = (has >> 6 & 1 != 0).then(|| usize::from(b.byte()) % n);
        devs.push(Dev { parent, adr: has & 1 != 0, sta, ej0, lck, rmv, dck, ejd });
    }
    devs
}

fn under(aml: &Aml, mut t: Id, a: Id) -> bool {
    for _ in 0..64 {
        let Some(p) = aml.ns.get(t).map(|e| e.parent).filter(|p| *p != t) else { return false };
        if p == a {
            return true;
        }
        t = p;
    }
    false
}

/// The check's devices walked under a clock the input moves, 0 to 2.75 s a
/// read in quarter seconds, so it lands on the limit itself: the devices
/// looked at are the first ones, in order; the notified one always; and the
/// walk stops at the first read at or past the limit.
fn checked_in_time(b: &mut Bytes, t: &[Id]) {
    let steps: Vec<u64> = (0..=t.len()).map(|_| u64::from(b.byte() % 12) * 250).collect();
    let (mut now, mut reads) = (0u64, steps.iter());
    let mut clock = || {
        now += reads.next().copied().unwrap_or(0);
        now
    };
    let mut seen = Vec::new();
    let l = bounded(t, &mut clock, &mut |x| seen.push(x));
    assert_eq!(seen[..], t[..l.looked], "the devices looked at, in order");
    assert_eq!(l.of, t.len());
    let spent = |k: usize| steps[1..=k].iter().sum::<u64>();
    let want = (1..t.len()).find(|&i| spent(i + 1) >= CHECK_LIMIT_MS).unwrap_or(t.len());
    assert_eq!(l.looked, want, "where the time ran out");
    assert_eq!(l.cut(), want < t.len());
}

fn notify_path(data: &[u8]) {
    let mut b = Bytes(data);
    let devs = devices(&mut b);
    let roots = (0..devs.len()).filter(|i| devs[*i].parent.is_none());
    let aml_bytes: Vec<u8> = roots.flat_map(|i| device(&devs, i)).collect();
    let mut aml = Aml::default();
    let mut hw = Hostile { answers: b.0, at: 0, clock: 0 };
    let loaded =
        Machine::new(&mut aml, &mut hw, LIMITS).load_table(&mut aml, table(b"DSDT", &aml_bytes));
    assert!(loaded.is_ok(), "a table the target wrote did not load: {loaded:?} {aml_bytes:02x?}");
    let ids: Vec<Id> = (0..devs.len())
        .map(|i| resolve_text(&aml.ns, ROOT, &path(&devs, i)).expect("every device defined"))
        .collect();
    let mut eval = |aml: &mut Aml, id: Id, args: Vec<Object>| {
        Machine::new(aml, &mut hw, LIMITS).evaluate(aml, id, args)
    };

    for (i, (d, &id)) in devs.iter().zip(&ids).enumerate() {
        let value = b.byte();
        let c = check(value);
        assert_eq!(c.is_some(), matches!(value, 0 | 1 | 3 | 4), "Notify {value:#x}");
        let deep = c.is_some_and(Check::deep);
        assert_eq!(deep, value <= 1, "Notify {value:#x} looks below");
        let t = targets(&aml, id, deep);
        assert_eq!(t[0], id, "the notified device first");
        assert!(t.len() <= 256);
        for (k, x) in t.iter().enumerate().skip(1) {
            assert!(!t[..k].contains(x), "a device covered twice");
            assert!(aml.ns.get(*x).is_some_and(|e| e.kind == Kind::Device));
            assert!(under(&aml, *x, id), "a device covered that is not below");
            let p = aml.ns.get(*x).unwrap().parent;
            assert!(t[..k].contains(&p), "a device covered before its parent");
        }
        let below = (0..devs.len()).filter(|k| *k != i && under(&aml, ids[*k], id)).count();
        assert_eq!(t.len(), if deep { 1 + below } else { 1 }, "what a check covers");
        checked_in_time(&mut b, &t);

        let sta_int = d.sta.map_or(Some(0x0F), Answer::int);
        assert_eq!(present(&mut aml, &mut eval, id), sta_int.map(|s| s & 1 != 0), "_STA");
        assert_eq!(ejectable(&aml, id), d.ej0.is_some());
        let got = eject(&mut aml, &mut eval, id);
        match d.ej0 {
            None => assert_eq!(got, Err(EjectError::NotEjectable)),
            Some(Answer::Loop) => assert!(matches!(got, Err(EjectError::Fault(_)))),
            Some(_) => assert_eq!(got, Ok(())),
        }
        assert_eq!(lockable(&aml, id), d.lck.is_some());
        let on = value & 1 != 0;
        let got = lock(&mut aml, &mut eval, id, on);
        assert_eq!(got.is_none(), d.lck.is_none(), "_LCK");
        assert_eq!(got.is_some_and(|r| r.is_err()), d.lck == Some(Answer::Loop), "_LCK");
        let want = d.rmv.and_then(Answer::int) == Some(1);
        assert_eq!(removable(&mut aml, &mut eval, id), want, "_RMV");
        assert_eq!(is_dock(&aml, id), d.dck.is_some());
        let got = dock(&mut aml, &mut eval, id, on);
        let want = d.dck.map(|a| match a {
            Answer::Loop => None,
            a => Some(a.int() == Some(1)),
        });
        assert_eq!(got.map(|r| r.ok()), want, "_DCK");
        if d.dck.is_some() {
            let mut got = dependents(&mut aml, &mut eval, id);
            let mut want: Vec<Id> =
                (0..devs.len()).filter(|k| devs[*k].ejd == Some(i)).map(|k| ids[k]).collect();
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want, "the devices whose _EJD names the dock");
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Lock(bool),
    Undock,
    Eject,
}

struct Told<'a> {
    answers: Bytes<'a>,
    ran: Vec<Step>,
}

impl Told<'_> {
    fn answer(&mut self, s: Step) -> bool {
        self.ran.push(s);
        self.answers.byte() & 1 == 0
    }
}

impl Steps for Told<'_> {
    fn lock(&mut self, on: bool) -> bool {
        self.answer(Step::Lock(on))
    }
    fn undock(&mut self) -> bool {
        self.answer(Step::Undock)
    }
    fn eject(&mut self) -> bool {
        self.answer(Step::Eject)
    }
}

fn eject_order(data: &[u8]) {
    let (&flags, rest) = data.split_first().unwrap_or((&0, &[]));
    let bit = |n: u8| flags >> n & 1 != 0;
    let h = Has { ej0: bit(0), removable: bit(1), lck: bit(2), dock: bit(3) };
    let mut s = Told { answers: Bytes(rest), ran: Vec::new() };
    let got = release(&mut s, h);
    let ran = s.ran;
    let at = |x: Step| ran.iter().position(|r| *r == x);
    assert!(ran.iter().filter(|r| **r == Step::Eject).count() <= 1, "_EJ0 twice: {ran:?}");
    assert!(ran.len() <= 4, "{ran:?}");
    if !h.ej0 && !h.removable {
        assert_eq!((got, ran.len()), (Err(Stopped::NotRemovable), 0));
        return;
    }
    assert_eq!(h.lck, ran.first() == Some(&Step::Lock(false)), "the unlock first: {ran:?}");
    assert!(h.dock || at(Step::Undock).is_none());
    assert!(h.ej0 || at(Step::Eject).is_none());
    if let (Some(u), Some(e)) = (at(Step::Undock), at(Step::Eject)) {
        assert!(u < e, "the undock before _EJ0: {ran:?}");
    }
    match got {
        Ok(Released::ByFirmware) => assert_eq!(ran.last(), Some(&Step::Eject)),
        Ok(Released::ForTheUser) => assert!(!h.ej0 && h.removable && at(Step::Eject).is_none()),
        Err(Stopped::Unlock) => assert_eq!(ran, [Step::Lock(false)]),
        Err(_) if h.lck => assert_eq!(ran.last(), Some(&Step::Lock(true)), "locked again"),
        Err(_) => assert!(!ran.contains(&Step::Lock(true))),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&split, rest)) = data.split_first() else { return };
    let (a, b) = rest.split_at((usize::from(split) * rest.len() / 256).min(rest.len()));
    notify_path(a);
    eject_order(b);
});
