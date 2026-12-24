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

//! The buttons and the lid over firmware the input writes: up to ten
//! devices whose _HID and _CID name the power button, the sleep button,
//! the lid, a battery, an adapter or ids that only look like them, each
//! as an EISA integer or as a string, and whose _STA and _LID answer an
//! integer, a string, a package or never end. The inventory lists every
//! device with the ids it was given; each is found as the button its ids
//! name, the power button before the sleep button before the lid, however
//! the id was written, and an id that only looks like one is none; _STA is
//! read as firmware answered, a fault or a wrong kind of answer reading as
//! nothing there; and _LID reads open or closed only from an integer, any
//! other answer, or none, leaving the lid's state unknown. Nothing may
//! panic, and the interpreter's step budget (smaller here than the
//! service's) ends every evaluation.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::button::{button_of, lid_open, Button};
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::namespace::{Id, ROOT};
use nonos_aml::object::Object;
use nonos_aml::platform::{inventory, resolve_text};

#[path = "aml_host.rs"]
mod host;
use host::{table, Hostile};

const DEVICES: usize = 10;
const LIMITS: ExecLimits = ExecLimits { steps: 20_000, ..ExecLimits::DEFAULT };

/// The ids firmware may give, and whether each is a PNP id an EISA integer
/// can carry.
const IDS: [(&[u8], bool); 8] = [
    (b"PNP0C0C", true),
    (b"PNP0C0E", true),
    (b"PNP0C0D", true),
    (b"PNP0C0A", true),
    (b"ACPI0003", false),
    (b"PNP0C0DX", false),
    (b"pnp0c0d", false),
    (b"PNP0C0F", true),
];

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Int(u8),
    Loop,
    Str,
    Pkg,
}

impl Answer {
    fn pick(b: &mut Bytes) -> Answer {
        match b.byte() % 4 {
            0 => Answer::Int(b.byte()),
            1 => Answer::Loop,
            2 => Answer::Str,
            _ => Answer::Pkg,
        }
    }
}

/// One id: which of IDS, and whether written as an EISA integer.
#[derive(Clone, Copy)]
struct IdAt {
    which: usize,
    eisa: bool,
}

struct Dev {
    hid: Option<IdAt>,
    cids: Vec<IdAt>,
    cid_package: bool,
    sta: Option<Answer>,
    lid: Option<Answer>,
}

fn name(i: usize) -> [u8; 4] {
    [b'B', b'T', b'N', b"0123456789"[i]]
}

fn pkg(body: &[u8]) -> Vec<u8> {
    let n = body.len();
    let mut out = if n < 63 {
        vec![(n + 1) as u8]
    } else {
        let l = n + 2;
        vec![0x40 | (l & 15) as u8, (l >> 4) as u8]
    };
    out.extend_from_slice(body);
    out
}

fn eisa(id: &[u8]) -> u32 {
    let c = |k: usize| u16::from(id[k] - 0x40) & 0x1F;
    let hex = |k: usize| (id[k] as char).to_digit(16).unwrap() as u8;
    let w = c(0) << 10 | c(1) << 5 | c(2);
    u32::from_le_bytes([(w >> 8) as u8, w as u8, hex(3) << 4 | hex(4), hex(5) << 4 | hex(6)])
}

fn id_obj(a: IdAt) -> Vec<u8> {
    let (text, can) = IDS[a.which];
    if a.eisa && can {
        [&[0x0C][..], &eisa(text).to_le_bytes()].concat()
    } else {
        [&[0x0D][..], text, &[0]].concat()
    }
}

fn term(a: Answer) -> Vec<u8> {
    match a {
        Answer::Int(v) => vec![0xA4, 0x0A, v],
        Answer::Loop => [&[0xA2][..], &pkg(&[0x01])].concat(),
        Answer::Str => vec![0xA4, 0x0D, b'x', 0],
        Answer::Pkg => [&[0xA4, 0x12][..], &pkg(&[1, 0x0A, 1])].concat(),
    }
}

fn method(seg: &[u8; 4], a: Answer) -> Vec<u8> {
    let body = [&seg[..], &[0], &term(a)].concat();
    [&[0x14][..], &pkg(&body)].concat()
}

fn device(i: usize, d: &Dev) -> Vec<u8> {
    let mut body = name(i).to_vec();
    if let Some(h) = d.hid {
        body.extend([&[0x08][..], b"_HID", &id_obj(h)].concat());
    }
    if d.cid_package {
        let items: Vec<u8> = d.cids.iter().flat_map(|c| id_obj(*c)).collect();
        let p = [&[0x12][..], &pkg(&[&[d.cids.len() as u8][..], &items].concat())].concat();
        body.extend([&[0x08][..], b"_CID", &p].concat());
    } else if let Some(c) = d.cids.first() {
        body.extend([&[0x08][..], b"_CID", &id_obj(*c)].concat());
    }
    if let Some(a) = d.sta {
        body.extend(method(b"_STA", a));
    }
    if let Some(a) = d.lid {
        body.extend(method(b"_LID", a));
    }
    [&[0x5B, 0x82][..], &pkg(&body)].concat()
}

fn pick_id(b: &mut Bytes) -> IdAt {
    let x = b.byte();
    IdAt { which: usize::from(x & 7), eisa: x & 8 != 0 }
}

fn devices(b: &mut Bytes) -> Vec<Dev> {
    let n = 1 + usize::from(b.byte()) % DEVICES;
    (0..n)
        .map(|_| {
            let has = b.byte();
            let hid = (has & 1 != 0).then(|| pick_id(b));
            let cids: Vec<IdAt> = (0..usize::from(has >> 1 & 3)).map(|_| pick_id(b)).collect();
            let cid_package = has & 8 != 0 || cids.len() > 1;
            let sta = (has & 16 != 0).then(|| Answer::pick(b));
            let lid = (has & 32 != 0).then(|| Answer::pick(b));
            Dev { hid, cids, cid_package, sta, lid }
        })
        .collect()
}

/// The button the ids name: an id is its text, however it was written.
fn want(d: &Dev) -> Option<Button> {
    let names: Vec<&[u8]> = d.hid.iter().chain(d.cids.iter()).map(|a| IDS[a.which].0).collect();
    let has = |id: &[u8]| names.contains(&id);
    [(&b"PNP0C0C"[..], Button::Power), (b"PNP0C0E", Button::Sleep), (b"PNP0C0D", Button::Lid)]
        .into_iter()
        .find_map(|(id, btn)| has(id).then_some(btn))
}

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes(data);
    let devs = devices(&mut b);
    let aml_bytes: Vec<u8> = devs.iter().enumerate().flat_map(|(i, d)| device(i, d)).collect();
    let mut aml = Aml::default();
    let mut hw = Hostile { answers: b.0, at: 0, clock: 0 };
    let loaded =
        Machine::new(&mut aml, &mut hw, LIMITS).load_table(&mut aml, table(b"DSDT", &aml_bytes));
    assert!(loaded.is_ok(), "a table the target wrote did not load: {loaded:?}");
    let path = |i: usize| [&b"\\"[..], &name(i)].concat();
    let ids: Vec<Id> =
        (0..devs.len()).map(|i| resolve_text(&aml.ns, ROOT, &path(i)).expect("defined")).collect();
    let mut eval = |aml: &mut Aml, id: Id, args: Vec<Object>| {
        Machine::new(aml, &mut hw, LIMITS).evaluate(aml, id, args)
    };
    let (found, failed) = inventory(&mut aml, &mut eval);
    assert_eq!(found.iter().map(|d| d.id).collect::<Vec<_>>(), ids, "every device, in order");
    for ((d, info), &id) in devs.iter().zip(&found).zip(&ids) {
        assert_eq!(info.hid.is_some(), d.hid.is_some(), "the _HID given");
        assert_eq!(info.cids.len(), d.cids.len(), "the _CID given");
        assert_eq!(button_of(info), want(d), "the button its ids name");
        let sta = match d.sta {
            None => 0x0F,
            Some(Answer::Int(v)) => u64::from(v),
            Some(_) => 0,
        };
        assert_eq!(info.sta, sta, "_STA as answered");
        let sta_failed = matches!(d.sta, Some(a) if !matches!(a, Answer::Int(_)));
        assert_eq!(failed.iter().any(|f| f.0 == id), sta_failed, "a failed _STA is listed");
        let Some(l) = aml.ns.child(id, *b"_LID") else {
            assert!(d.lid.is_none());
            continue;
        };
        let r = Machine::new(&mut aml, &mut hw, LIMITS).evaluate(&mut aml, l, Vec::new());
        let open = r.as_ref().ok().and_then(lid_open);
        let want = match d.lid {
            Some(Answer::Int(v)) => Some(v != 0),
            _ => None,
        };
        assert_eq!(open, want, "_LID as answered");
        assert_eq!(r.is_err(), d.lid == Some(Answer::Loop), "only a _LID that never ends faults");
    }
});
