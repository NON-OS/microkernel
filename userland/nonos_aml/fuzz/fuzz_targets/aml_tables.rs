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

//! A hostile SSDT loaded after a good DSDT: handed over cut short, larger
//! than the size limit, with a checksum off, out of order, nested past the
//! depth limit, or its AML run inside, after or before a loop that never
//! ends. The first byte picks the shape, the second how far; the rest is AML.
//!
//! Each shape is refused exactly as its rule says, at the offset it names.
//! Whatever the table, the load stops within its step budget, and a table
//! refused leaves every name as it found them, so the next table still loads.

#![no_main]

use std::collections::BTreeSet;

use libfuzzer_sys::fuzz_target;
use nonos_aml::arena::Limits;
use nonos_aml::error::ErrorKind;
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::namespace::{absolute, Seg};

#[path = "aml_host.rs"]
mod host;
use host::{table, Hostile};

/// The size limit the oversized shape runs under, so a run need not build
/// megabytes to pass the real one.
const SMALL_TABLE: usize = 512;

/// A budget a run spends in well under the libFuzzer timeout; what is
/// checked is that the load keeps inside it, whatever its size.
const LIMITS: ExecLimits =
    ExecLimits { steps: 100_000, time_ms: 1_000, alloc: 1 << 20, ..ExecLimits::DEFAULT };

/// Name (XXXX, 0x2A) and a device below the root, for the SSDT to meet.
const DSDT: &[u8] = b"\x08XXXX\x0a\x2a\x5b\x82\x05DEV0";
/// Name (ZZZZ, One): the table loaded after a refusal.
const NEXT: &[u8] = b"\x08ZZZZ\x01";

/// A PkgLength covering `n` bytes after it, in the shortest of its forms.
fn pkg(n: usize) -> Vec<u8> {
    for extra in 0..4usize {
        let total = n + 1 + extra;
        let fits = if extra == 0 { total < 0x40 } else { total < 1 << (4 + 8 * extra) };
        if fits {
            let mut v = vec![(extra as u8) << 6 | (total & 0x0F) as u8];
            if extra == 0 {
                v[0] = total as u8;
            }
            v.extend((0..extra).map(|i| (total >> (4 + 8 * i)) as u8));
            return v;
        }
    }
    unreachable!("no table holds a package this long")
}

/// While (One) { body }
fn forever(body: &[u8]) -> Vec<u8> {
    let inner = [&[0x01u8][..], body].concat();
    [&[0xA2u8][..], &pkg(inner.len()), &inner].concat()
}

/// `n` Scope (\) levels around `body`.
fn nested(n: usize, body: &[u8]) -> Vec<u8> {
    (0..n).fold(body.to_vec(), |inner, _| {
        let inner = [&[b'\\', 0x00][..], &inner].concat();
        [&[0x10u8][..], &pkg(inner.len()), &inner].concat()
    })
}

/// Every name the namespace holds, as its path from the root.
fn names(aml: &Aml) -> BTreeSet<Vec<Seg>> {
    (0..aml.ns.len() as u32)
        .filter(|id| aml.ns.get(*id).is_some())
        .map(|id| absolute(&aml.ns, id))
        .collect()
}

fuzz_target!(|data: &[u8]| {
    let [shape, far, body @ ..] = data else {
        return;
    };
    let (shape, far) = (*shape % 7, usize::from(*far));
    let mut aml = match shape {
        2 => Aml::new(Limits { max_table: SMALL_TABLE, ..Limits::DEFAULT }),
        _ => Aml::default(),
    };
    let mut host = Hostile { answers: body, at: 0, clock: 0 };
    let dsdt = table(b"DSDT", DSDT);
    assert!(Machine::new(&mut aml, &mut host, LIMITS).load_table(&mut aml, dsdt).is_ok());
    let before = names(&aml);

    let mut ssdt = table(if shape == 4 { b"DSDT" } else { b"SSDT" }, body);
    // The refusal the shape must give, and where when the rule says.
    let mut expect: Option<(ErrorKind, Option<u32>)> = None;
    // A table that must not load, refused for its budget or its AML.
    let mut never = false;
    match shape {
        // Handed over cut short: the length field claims bytes that are not there.
        1 => {
            let cut = far * ssdt.len() / 256;
            ssdt.truncate(cut);
            expect = Some((ErrorKind::Header, Some(if cut < 36 { 0 } else { 4 })));
        }
        2 if ssdt.len() > SMALL_TABLE => expect = Some((ErrorKind::Size, Some(4))),
        3 => {
            ssdt[9] = ssdt[9].wrapping_add(1 + (far % 255) as u8);
            expect = Some((ErrorKind::Checksum, Some(9)));
        }
        // A second DSDT, after the first.
        4 => expect = Some((ErrorKind::Signature, Some(0))),
        // Past the depth limit the parser stops before it reaches the AML inside.
        5 => {
            let levels = far % 100;
            ssdt = table(b"SSDT", &nested(levels, body));
            if levels > Limits::DEFAULT.max_depth as usize {
                expect = Some((ErrorKind::Depth, None));
            }
        }
        // The AML inside the loop; after it, where the walk must not go; or
        // before it, so what it defined must be taken back out.
        6 if far % 3 == 0 => {
            ssdt = table(b"SSDT", &forever(body));
            if body.is_empty() {
                expect = Some((ErrorKind::Budget, None));
            }
        }
        6 => {
            let (lead, tail) = if far % 3 == 1 { (&[][..], body) } else { (body, &[][..]) };
            ssdt = table(b"SSDT", &[lead, &forever(&[]), tail].concat());
            // AML before the loop may claim it as its own, so only a loop at
            // the top is sure to run.
            never = lead.is_empty();
        }
        _ => {}
    }

    let mut machine = Machine::new(&mut aml, &mut host, LIMITS);
    let got = machine.load_table(&mut aml, ssdt);
    let steps = machine.steps();
    drop(machine);
    assert!(steps <= LIMITS.steps + 1, "{steps} steps past the budget");
    assert!(!never || got.is_err(), "a table with a loop at its top loaded");
    if let Some((kind, at)) = expect {
        let e = got.expect_err("a hostile shape loaded");
        assert_eq!(e.kind, kind, "shape {shape}");
        assert!(at.is_none_or(|at| e.at == at), "shape {shape} refused at {}", e.at);
    }
    let after = names(&aml);
    if got.is_err() {
        assert_eq!(before, after, "a refused table left its names behind");
        let next = table(b"SSDT", NEXT);
        assert!(
            Machine::new(&mut aml, &mut host, LIMITS).load_table(&mut aml, next).is_ok(),
            "the next table did not load"
        );
    } else {
        assert!(before.is_subset(&after), "a table that loaded took a name away");
    }
});
