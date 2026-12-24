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

//! A bridge's PCI interrupt routing table over firmware the input writes:
//! up to 60 entries, each straight to a GSI, through a link device whose
//! current resources name an interrupt, through one whose _CRS faults, or
//! not an entry: not a package, too few parts, a pin past INTD, an address
//! past 32 bits, a string where the address goes, or a string for the
//! source. Every entry is accounted for once, in table order: one that is
//! an entry is kept as its slot, pin and interrupt (the link's at the
//! index, none past its resources, none for a GSI past 32 bits), and every
//! other one is refused alone, with why or for its link, the rest kept.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::namespace::{Id, ROOT};
use nonos_aml::object::Object;
use nonos_aml::platform::{resolve_text, routes, PrtRefused, PrtWhy, Route};

#[path = "aml_host.rs"]
mod host;
use host::{table, Hostile};

const ENTRIES: usize = 60;
const LIMITS: ExecLimits = ExecLimits { steps: 20_000, ..ExecLimits::DEFAULT };

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Direct { slot: u8, pin: u8, gsi: u64 },
    Link { slot: u8, pin: u8, index: u8 },
    BadLink { slot: u8, pin: u8 },
    NotPackage,
    TooFew,
    NoSuchPin(u8),
    WideAddress,
    StringAddress,
    StringSource,
}

fn pkg(body: &[u8]) -> Vec<u8> {
    let n = body.len();
    let mut out = if n < 63 {
        vec![(n + 1) as u8]
    } else if n + 2 < 1 << 12 {
        vec![0x40 | ((n + 2) & 15) as u8, ((n + 2) >> 4) as u8]
    } else {
        vec![0x80 | ((n + 3) & 15) as u8, ((n + 3) >> 4) as u8, ((n + 3) >> 12) as u8]
    };
    out.extend_from_slice(body);
    out
}

fn dword(v: u32) -> Vec<u8> {
    [&[0x0C][..], &v.to_le_bytes()].concat()
}

fn qword(v: u64) -> Vec<u8> {
    [&[0x0E][..], &v.to_le_bytes()].concat()
}

fn byte(v: u8) -> Vec<u8> {
    vec![0x0A, v]
}

fn string(s: &[u8]) -> Vec<u8> {
    [&[0x0D][..], s, &[0]].concat()
}

/// \_SB.LNKA as a name in an entry: RootChar, DualNamePrefix, two segments.
fn link_name(seg: &[u8; 4]) -> Vec<u8> {
    [&b"\\"[..], &[0x2E], b"_SB_", seg].concat()
}

fn package(elements: &[Vec<u8>]) -> Vec<u8> {
    [&[0x12][..], &pkg(&[&[elements.len() as u8][..], &elements.concat()].concat())].concat()
}

fn address(slot: u8) -> Vec<u8> {
    dword(u32::from(slot) << 16 | 0xFFFF)
}

fn entry(k: Kind) -> Vec<u8> {
    match k {
        Kind::Direct { slot, pin, gsi } => {
            package(&[address(slot), byte(pin), byte(0), qword(gsi)])
        }
        Kind::Link { slot, pin, index } => {
            package(&[address(slot), byte(pin), link_name(b"LNKA"), byte(index)])
        }
        Kind::BadLink { slot, pin } => {
            package(&[address(slot), byte(pin), link_name(b"LNKB"), byte(0)])
        }
        Kind::NotPackage => byte(7),
        Kind::TooFew => package(&[address(1), byte(0), byte(0)]),
        Kind::NoSuchPin(p) => package(&[address(1), byte(p), byte(0), byte(9)]),
        Kind::WideAddress => package(&[qword(1 << 33), byte(0), byte(0), byte(9)]),
        Kind::StringAddress => package(&[string(b"x"), byte(0), byte(0), byte(9)]),
        Kind::StringSource => package(&[address(1), byte(0), string(b"LNKA"), byte(0)]),
    }
}

fn pick(b: &mut Bytes) -> Kind {
    let (slot, pin) = (b.byte() % 32, b.byte() % 4);
    match b.byte() % 9 {
        0 | 1 => {
            let gsi = match b.byte() % 3 {
                0 => u64::from(b.byte()),
                1 => u64::from(u32::MAX),
                _ => 1 << 32,
            };
            Kind::Direct { slot, pin, gsi }
        }
        2 | 3 => Kind::Link { slot, pin, index: b.byte() % 3 },
        4 => Kind::BadLink { slot, pin },
        5 => Kind::NotPackage,
        6 => Kind::TooFew,
        7 => Kind::NoSuchPin(4 + b.byte() % 252),
        _ => match b.byte() % 3 {
            0 => Kind::WideAddress,
            1 => Kind::StringAddress,
            _ => Kind::StringSource,
        },
    }
}

/// An IRQ descriptor (ACPI 6.5, 6.4.2.1) naming `irq`, and the end tag.
fn crs(irq: u8) -> Vec<u8> {
    let mask = 1u16 << (irq % 16);
    let body = [&[0x22][..], &mask.to_le_bytes(), &[0x79, 0x00]].concat();
    let buf = [&[0x0A, body.len() as u8][..], &body].concat();
    [&[0x11][..], &pkg(&buf)].concat()
}

fn device(seg: &[u8; 4], body: &[u8]) -> Vec<u8> {
    [&[0x5B, 0x82][..], &pkg(&[&seg[..], body].concat())].concat()
}

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes(data);
    let irq = b.byte() % 16;
    let n = usize::from(b.byte()) % (ENTRIES + 1);
    let kinds: Vec<Kind> = (0..n).map(|_| pick(&mut b)).collect();
    let entries: Vec<Vec<u8>> = kinds.iter().map(|k| entry(*k)).collect();
    let lnka = device(b"LNKA", &[&[0x08][..], b"_CRS", &crs(irq)].concat());
    let loops = [&b"_CRS"[..], &[0], &[0xA2], &pkg(&[0x01])].concat();
    let lnkb = device(b"LNKB", &[&[0x14][..], &pkg(&loops)].concat());
    let bridge = device(b"PCI0", &[&[0x08][..], b"_PRT", &package(&entries)].concat());
    let body = [&b"\\_SB_"[..], &lnka, &lnkb, &bridge].concat();
    let scope = [&[0x10][..], &pkg(&body)].concat();
    let mut aml = Aml::default();
    let mut hw = Hostile { answers: &[], at: 0, clock: 0 };
    let loaded =
        Machine::new(&mut aml, &mut hw, LIMITS).load_table(&mut aml, table(b"DSDT", &scope));
    assert!(loaded.is_ok(), "a table the target wrote did not load: {loaded:?}");
    let at = |aml: &Aml, p: &[u8]| resolve_text(&aml.ns, ROOT, p).expect("defined");
    let (pci, link): (Id, Id) = (at(&aml, b"\\_SB_.PCI0"), at(&aml, b"\\_SB_.LNKA"));
    let mut eval = |aml: &mut Aml, id: Id, args: Vec<Object>| {
        Machine::new(aml, &mut hw, LIMITS).evaluate(aml, id, args)
    };
    let got = routes(&mut aml, &mut eval, pci).expect("a _PRT").expect("a package");
    let (mut kept, mut refused) = (Vec::new(), Vec::new());
    for (i, k) in kinds.iter().enumerate() {
        let route = |slot: u8, pin: u8, link, gsi| Route { slot: slot.into(), pin, link, gsi };
        match *k {
            Kind::Direct { slot, pin, gsi } => {
                kept.push(route(slot, pin, None, u32::try_from(gsi).ok()))
            }
            Kind::Link { slot, pin, index } => {
                kept.push(route(slot, pin, Some(link), (index == 0).then_some(u32::from(irq % 16))))
            }
            Kind::BadLink { .. } => refused.push((i, None)),
            Kind::NotPackage => refused.push((i, Some(PrtWhy::NotPackage))),
            Kind::TooFew => refused.push((i, Some(PrtWhy::TooFew))),
            Kind::NoSuchPin(_) => refused.push((i, Some(PrtWhy::NoSuchPin))),
            Kind::WideAddress => refused.push((i, Some(PrtWhy::WideAddress))),
            Kind::StringAddress => refused.push((i, Some(PrtWhy::NotInteger))),
            Kind::StringSource => refused.push((i, Some(PrtWhy::BadSource))),
        }
    }
    assert_eq!(got.routes, kept, "the entries kept, in table order");
    let why: Vec<(usize, Option<PrtWhy>)> = got
        .refused
        .iter()
        .map(|r| match r {
            PrtRefused::Entry(i, w) => (*i, Some(*w)),
            PrtRefused::Link(i, _) => (*i, None),
            PrtRefused::TooMany(c) => panic!("{c} past the bound in {n} entries"),
        })
        .collect();
    assert_eq!(why, refused, "each entry refused alone, with why");
    assert_eq!(got.routes.len() + got.refused.len(), n, "every entry accounted for once");
});
