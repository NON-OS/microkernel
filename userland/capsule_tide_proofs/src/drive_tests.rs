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
//! The parts of a model on the signed models drive: found by the digests the
//! catalogue pins and read back byte for byte at any offset and length; a
//! drive that lacks a part, or holds it at another length, is not used; a
//! chunk changed after the drive was found fails its reads as a digest
//! mismatch; and no read of the device asks for more than 32 KiB.

use crate::drive_model::ModelDrive;
use nonos_hash::sha256;
use nonos_pkg_drive::pack::{Item, Source};
use nonos_pkg_drive::testing::{Anchor, Mem};
use nonos_pkg_drive::{Error, Role};

/// Bytes that do not repeat, so a run of them is found once in an image.
fn bytes(n: usize, seed: u8) -> Vec<u8> {
    let mut x = 0x9E37_79B9_7F4A_7C15u64 ^ u64::from(seed);
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

fn file(data: &[u8]) -> Item {
    Item::File { source: Source::Bytes(data.to_vec()), mode: 0o444, sha256: Some(sha256(data)) }
}

/// A signed models drive holding `parts` under m/, as the packer lays them.
fn drive(parts: &[Vec<u8>]) -> Mem {
    let names: Vec<String> = (0..parts.len()).map(|i| format!("m/p{i}.gguf")).collect();
    let mut items = vec![("m", Item::Dir { mode: 0o555 })];
    items.extend(names.iter().zip(parts).map(|(n, p)| (n.as_str(), file(p))));
    Mem::new(Anchor::new(7).image(&items, Role::Models, 1))
}

fn pinned(parts: &[Vec<u8>]) -> Vec<(u64, [u8; 32])> {
    parts.iter().map(|p| (p.len() as u64, sha256(p))).collect()
}

#[test]
fn every_part_reads_back_byte_for_byte() {
    let parts = vec![bytes(300_000, 1), bytes(70_001, 2)];
    let mem = drive(&parts);
    let mut d =
        ModelDrive::find(&mem, &pinned(&parts)).unwrap().expect("the drive holds the model");
    for (k, p) in parts.iter().enumerate() {
        for (at, len) in
            [(0usize, 1usize), (0, p.len()), (65_535, 2), (65_536, 70_000), (p.len() - 7, 50)]
        {
            let mut out = vec![0u8; len];
            let n = d.read(k, at as u64, &mut out).unwrap();
            let want = &p[at..(at + len).min(p.len())];
            assert_eq!(&out[..n], want, "part {k} at {at} for {len}");
        }
        assert_eq!(d.read(k, p.len() as u64, &mut [0u8; 8]).unwrap(), 0, "0 at the part's end");
    }
}

#[test]
fn a_drive_without_the_model_at_its_length_is_not_used() {
    let parts = vec![bytes(5_000, 3), bytes(6_000, 4)];
    let mem = drive(&parts[..1]);
    assert!(ModelDrive::find(&mem, &pinned(&parts)).unwrap().is_none(), "a part missing");
    let mut wrong = pinned(&parts[..1]);
    wrong[0].0 += 1;
    assert!(ModelDrive::find(&mem, &wrong).unwrap().is_none(), "a part at another length");
}

#[test]
fn a_chunk_changed_after_the_drive_was_found_fails_as_a_digest() {
    let parts = vec![bytes(200_000, 5)];
    let mem = drive(&parts);
    let mut d = ModelDrive::find(&mem, &pinned(&parts)).unwrap().expect("found");
    let at = {
        let img = mem.img.borrow();
        img.windows(64).position(|w| w == &parts[0][100_000..100_064]).expect("the part's bytes")
    };
    mem.img.borrow_mut()[at] ^= 1;
    let mut out = vec![0u8; 4096];
    assert_eq!(d.read(0, 98_304, &mut out), Err(Error::Digest));
    assert_eq!(
        d.read(0, 0, &mut out).map(|n| out[..n] == parts[0][..n]),
        Ok(true),
        "other chunks read"
    );
}

#[test]
fn an_unsigned_or_garbled_header_is_refused() {
    let parts = vec![bytes(1_000, 6)];
    let mem = drive(&parts);
    mem.img.borrow_mut()[..8].fill(0);
    assert!(ModelDrive::find(&mem, &pinned(&parts)).is_err());
}

#[test]
fn no_read_of_the_device_asks_for_more_than_32_kib() {
    // Mem asserts each read is whole sectors and at most 32 KiB.
    let parts = vec![bytes(1 << 20, 8)];
    let mem = drive(&parts);
    let mut d = ModelDrive::find(&mem, &pinned(&parts)).unwrap().expect("found");
    let mut out = vec![0u8; 1 << 20];
    assert_eq!(d.read(0, 0, &mut out), Ok(1 << 20));
    assert_eq!(out, parts[0]);
    assert!(mem.reads.get() >= (1 << 20) / (32 << 10), "{} reads", mem.reads.get());
}
