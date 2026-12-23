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

//! Any bytes as the APEI tables and records firmware leaves for capsule_acpi
//! (ACPI 6.5, chapter 18), through `hest`, `bert`, `parse_block` and
//! `record` of `src/apei` as they ship: none panics; a HEST gives no more
//! sources than it counts or than 256, of known types only, a GHES only for
//! types 9 and 10; a BERT names a region only when both its address and
//! length are set; and an error status block is taken exactly when its
//! data length fits, its entries the bytes laid end to end at their places
//! by an independent walk, no more than 64 of them.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::apei::{bert, hest, parse_block, record, Record, MEMORY, PCIE, PROCESSOR};

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// The entries of a block's data by ACPI 6.5 18.3.2.7.1: a 64-byte header,
/// 72 from revision 3.0, then the data its length names; the walk ends at
/// the first that does not fit, or at 64.
fn entries(d: &[u8]) -> Vec<([u8; 16], u32, Vec<u8>)> {
    let (mut out, mut at) = (Vec::new(), 0usize);
    while out.len() < 64 && d.len() >= at + 64 {
        let e = &d[at..];
        let head = if u16::from_le_bytes([e[20], e[21]]) >= 0x0300 { 72 } else { 64 };
        let len = word(e, 24) as usize;
        if e.len() < head + len {
            break;
        }
        out.push((e[..16].try_into().unwrap(), word(e, 16), e[head..head + len].to_vec()));
        at += head + len;
    }
    out
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, t)) = data.split_first() else { return };
    // Under bit 4 a HEST of 300 type 2 sources, or a block of 70 empty
    // entries, each from the input's own bytes, so the caps are reached.
    let long: Vec<u8>;
    let t = match (pick & 0x10 != 0, pick % 4) {
        (true, 0) if t.len() >= 60 => {
            let mut s = t[40..60].to_vec();
            s[..2].copy_from_slice(&[2, 0]);
            long = [&t[..36], &300u32.to_le_bytes()[..], &s.repeat(300)].concat();
            &long[..]
        }
        (true, 2) if t.len() >= 84 => {
            let mut e = t[20..84].to_vec();
            e[20..28].fill(0);
            long = [&t[..12], &(70 * 64u32).to_le_bytes()[..], &t[16..20], &e.repeat(70)].concat();
            &long[..]
        }
        _ => t,
    };
    match pick % 4 {
        0 => {
            let sources = hest(t);
            let count = if t.len() >= 40 { word(t, 36) as usize } else { 0 };
            assert!(sources.len() <= count.min(256), "{} sources of {count}", sources.len());
            for s in &sources {
                assert!(matches!(s.kind, 0..=2 | 6..=11), "a source of type {}", s.kind);
                assert!(s.ghes.is_none() || matches!(s.kind, 9 | 10), "a GHES of type {}", s.kind);
                assert!(!s.enabled || s.kind != 2, "a type 2 source enabled");
            }
        }
        1 => {
            let want = (t.len() >= 48)
                .then(|| (u64::from_le_bytes(t[40..48].try_into().unwrap()), word(t, 36)));
            assert_eq!(bert(t), want.filter(|&(a, l)| a != 0 && l != 0), "the boot error region");
        }
        2 => {
            let fits = t.len() >= 20 && t.len() - 20 >= word(t, 12) as usize;
            let got = parse_block(t);
            assert_eq!(got.is_some(), fits, "a block of {} bytes", t.len());
            let Some(b) = got else { return };
            assert_eq!((b.status, b.severity), (word(t, 0), word(t, 16)), "the block's status");
            let walked = entries(&t[20..20 + word(t, 12) as usize]);
            let read: Vec<_> =
                b.entries.iter().map(|e| (e.section, e.severity, e.data.clone())).collect();
            assert_eq!(read, walked, "the entries at their places");
        }
        _ => {
            // The section GUID, one of the three read or the bytes given.
            let Some((g, d)) = t.split_first_chunk::<16>() else { return };
            let guid = [PROCESSOR, MEMORY, PCIE, *g][usize::from(pick >> 2) % 4];
            let r = record(&guid, d);
            let kind = match (guid, d.len()) {
                (PROCESSOR, n) if n >= 14 => 1,
                (MEMORY, n) if n >= 73 => 2,
                (PCIE, n) if n >= 120 => 3,
                _ => 0,
            };
            let got = match r {
                Record::Processor { .. } => 1,
                Record::Memory { .. } => 2,
                Record::Pcie { .. } => 3,
                Record::Other => 0,
            };
            assert_eq!(got, kind, "a section of {} bytes", d.len());
        }
    }
});
