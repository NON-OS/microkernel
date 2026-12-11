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

//! capsule_hwreport argv, boot flags and device records, every case of
//! the fields each decision reads.

use crate::pure::args::{ask, Ask, Refused};
use crate::pure::boot::{
    profile, unconfined, AIR_GAPPED, DMA_UNCONFINED, HARDENED, RECOVERY, SAFE,
};
use crate::pure::pci::{function, Record, BUS_KIND_PCI, FLAG_CLAIMED, FLAG_EXTERNAL};

const WORDS: [&[u8]; 11] = [
    b"",
    b"--seal",
    b"--sea",
    b"--seal ",
    b"x",
    b"--send",
    b"--sen",
    b"--print",
    b"-print",
    b"--with-receipt",
    b"--with-receip",
];

#[test]
fn every_argv_of_up_to_three_words() {
    for n in 0..=3usize {
        for pick in 0..WORDS.len().pow(n as u32) {
            let words: Vec<&[u8]> =
                (0..n).map(|i| WORDS[pick / WORDS.len().pow(i as u32) % WORDS.len()]).collect();
            let mut argv = b"hwreport".to_vec();
            for w in &words {
                argv.push(0);
                argv.extend_from_slice(w);
            }
            for trailing in [false, true] {
                let mut a = argv.clone();
                if trailing {
                    a.push(0);
                }
                let args: Vec<&&[u8]> = words.iter().filter(|w| !w.is_empty()).collect();
                let want = match args.as_slice() {
                    [] => Ok(Ask::Save),
                    [w] if **w == b"--print" => Ok(Ask::Print),
                    [w] if **w == b"--with-receipt" => Ok(Ask::SaveReceipt),
                    [w] if **w == b"--seal" => Ok(Ask::Seal),
                    [w] if **w == b"--send" => Ok(Ask::Send),
                    [_] => Err(Refused::Unknown),
                    _ => Err(Refused::TooMany),
                };
                assert_eq!(ask(&a), want, "{words:?} trailing={trailing}");
            }
        }
    }
    assert_eq!(ask(b""), Ok(Ask::Save));
}

#[test]
fn every_boot_flag_word_over_the_low_byte_and_a_high_bit() {
    let named = [
        (HARDENED, "hardened"),
        (SAFE, "safe"),
        (AIR_GAPPED, "air-gapped"),
        (RECOVERY, "recovery"),
    ];
    for low in 0..=0xFFu32 {
        for high in [0, 1 << 31] {
            let flags = low | high;
            let set: Vec<&str> =
                named.iter().filter(|(b, _)| flags & b != 0).map(|(_, n)| *n).collect();
            let want: &[u8] = match set.as_slice() {
                [] => b"standard",
                [one] => one.as_bytes(),
                _ => b"unknown",
            };
            assert_eq!(profile(flags), want, "{flags:#x}");
            assert_eq!(unconfined(flags), flags & DMA_UNCONFINED != 0);
        }
    }
}

#[test]
fn every_bus_kind_and_flag_byte() {
    for bus_kind in 0..=u8::MAX {
        for flags in 0..=0xFFu32 {
            let r = Record {
                bus_kind,
                vendor: 0x8086,
                device: 0x10d3,
                class: 2,
                subclass: 0,
                progif: 0,
                flags,
            };
            match function(&r) {
                None => assert_ne!(bus_kind, BUS_KIND_PCI),
                Some(f) => {
                    assert_eq!(bus_kind, BUS_KIND_PCI);
                    assert_eq!(
                        (f.vendor, f.device, f.class, f.subclass, f.progif),
                        (0x8086, 0x10d3, 2, 0, 0)
                    );
                    assert_eq!(f.claimed, flags & FLAG_CLAIMED != 0);
                    assert_eq!(f.external, flags & FLAG_EXTERNAL != 0);
                }
            }
        }
    }
}
