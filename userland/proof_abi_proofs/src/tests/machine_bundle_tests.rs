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

//! The machine bundle is NPSB1: the nonce in its head and one Device entry;
//! it reads back as written; a Capsule entry is counted as reported; an
//! Isolation entry, and a bundle NPSB1 refuses (no device, two, a torn or
//! changed byte), are none.

use nonos_proof_abi::{encode_machine, parse_machine};
use nonos_proof_bundle::{encoded_len, write, Entry, Kind, MAGIC};

fn framed(entries: &[Entry<'_>]) -> Vec<u8> {
    let mut out = vec![0u8; encoded_len(entries).expect("fits")];
    write(&[0x11; 32], entries, &mut out).expect("written");
    out
}

#[test]
fn a_bundle_is_npsb1_and_reads_back_as_written() {
    let b = encode_machine(&[0x11; 32], &[7, 8, 9]).expect("encodes");
    assert_eq!(&b[..5], MAGIC);
    let m = parse_machine(&b).expect("parses");
    assert_eq!((m.nonce, m.device, m.capsules), ([0x11; 32], &[7u8, 8, 9][..], 0));
    assert_eq!(encode_machine(&[0; 32], &[]), None, "no empty device entry");
}

#[test]
fn capsules_are_counted_and_anything_but_one_device_is_none() {
    let (dev, cap) =
        (Entry { kind: Kind::Device, bytes: &[1] }, Entry { kind: Kind::Capsule, bytes: &[2] });
    assert_eq!(parse_machine(&framed(&[dev, cap, cap])).map(|m| m.capsules), Some(2));
    let iso = Entry { kind: Kind::Isolation, bytes: &[3] };
    assert_eq!(parse_machine(&framed(&[dev, iso])), None, "an isolation entry");
    let b = encode_machine(&[0x11; 32], &[7, 8, 9]).expect("encodes");
    assert_eq!(parse_machine(&b[..b.len() - 1]), None, "torn");
    let mut c = b.clone();
    c[50] ^= 1;
    assert_eq!(parse_machine(&c), None, "a flipped byte breaks the digest");
}
