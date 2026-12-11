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

//! A models drive as the engine reads one: up to four files, each pinned by
//! a SHA-256, packed as the writer packs them, opened from the kept header
//! and found by their pins. The first byte of the input gives the files (1 to
//! 4); the next 8 pick a bit to flip and a place to start reading; the next
//! 4 are the files' pins (one byte repeated, so two files may share one);
//! the rest is split among the files. Then:
//! - each pin finds the first file in path order that carries it, and its
//!   bytes read back whole and from any offset;
//! - with one bit flipped anywhere in the image or in the kept header, the
//!   drive is refused, or every read gives the bytes of the file or an
//!   error: never other bytes.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::pack::{Item, Source};
use nonos_pkg_drive::reader::Drive;
use nonos_pkg_drive::testing::{packed, Mem};
use nonos_pkg_drive::Role;

type Files<'a> = Vec<(String, [u8; 32], &'a [u8])>;

fn files<'a>(n: usize, pins: &[u8; 4], data: &'a [u8]) -> Files<'a> {
    let part = data.len() / n;
    (0..n)
        .map(|i| {
            let end = if i + 1 == n { data.len() } else { (i + 1) * part };
            (format!("m{i}"), [pins[i]; 32], &data[i * part..end])
        })
        .collect()
}

/// Every pin read back through `d`: Ok only with the bytes of the file.
fn reads(d: &mut Drive<&Mem>, files: &Files<'_>, at: u64, whole: bool) {
    for (_, pin, _) in files {
        let Some(span) = d.model(pin) else {
            assert!(!whole, "a pinned file not found");
            continue;
        };
        let first = files.iter().find(|f| f.1 == *pin).expect("a file with the pin").2;
        assert_eq!(span.size, first.len() as u64, "a size the table does not hold");
        let from = at % (span.size + 1);
        let mut out = vec![0u8; span.size as usize + 1];
        match d.stream_at(span, from, &mut out) {
            Ok(n) => assert_eq!(&out[..n], &first[from as usize..], "bytes not the file's"),
            Err(e) => assert!(!whole, "the writer's image refused: {e:?}"),
        }
    }
}

fuzz_target!(|input: &[u8]| {
    let Some((&n, rest)) = input.split_first() else { return };
    let Some((pick, rest)) = rest.split_first_chunk::<8>() else { return };
    let Some((pins, data)) = rest.split_first_chunk::<4>() else { return };
    let pick = u64::from_le_bytes(*pick);
    let files = files(1 + (n & 3) as usize, pins, data);
    let items: Vec<(&str, Item)> = files
        .iter()
        .map(|(p, pin, b)| {
            (
                p.as_str(),
                Item::File { source: Source::Bytes(b.to_vec()), mode: 0o444, sha256: Some(*pin) },
            )
        })
        .collect();
    let img = packed(&items, Role::Models, 1);
    let block = img[..HEADER_BYTES].to_vec();
    let m = Mem::new(img.clone());
    let mut d =
        Drive::from_kept_header(&m, img.len() as u64, &block, 0).expect("the writer's image");
    reads(&mut d, &files, pick >> 3, true);
    let bit = 1u8 << (pick & 7);
    let at = (pick >> 3) as usize % img.len();
    let (mut img, mut block) = (img, block);
    if at < HEADER_BYTES && n & 4 != 0 {
        block[at] ^= bit;
    } else {
        img[at] ^= bit;
    }
    let len = img.len() as u64;
    let m = Mem::new(img);
    if let Ok(mut d) = Drive::from_kept_header(&m, len, &block, 0) {
        reads(&mut d, &files, pick >> 3, false);
    }
});
