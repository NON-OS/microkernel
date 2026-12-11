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

//! The reader over a device in memory that counts its reads and caps each
//! at 32 KiB, as the drive read of the kernel does: a drive opens only signed and
//! at or above the floor, every file reads back by read_at and stream_at, a
//! cached chunk is not read again, a byte changed on the device after open
//! is refused and never cached, and the cache keeps to its budget.

mod common;

use std::cell::{Cell, RefCell};

use common::dev::{anchor, big, device, open, Mem};
use common::{dir, image};
use nonos_pkg_drive::layout::CHUNK_BYTES;
use nonos_pkg_drive::Error;

#[test]
fn only_a_signed_drive_at_or_above_the_floor_opens() {
    let a = anchor();
    let m = device(&a);
    assert!(open(&m, &a, 1, 1 << 20).is_ok());
    assert_eq!(open(&m, &a, 2, 1 << 20).err(), Some(Error::Rollback));
    m.img.borrow_mut()[100] ^= 1;
    assert_eq!(open(&m, &a, 1, 1 << 20).err(), Some(Error::Signature));
    let small = Mem { img: RefCell::new(image(&[("a", dir())])), reads: Cell::new(0) };
    assert_eq!(open(&small, &a, 0, 0).err(), Some(Error::Signature), "unsigned");
}

#[test]
fn every_file_reads_back_cached_and_streamed() {
    let a = anchor();
    let m = device(&a);
    let mut d = open(&m, &a, 1, 1 << 20).unwrap();
    let f = d.file(b"lib/librustc_driver.so").unwrap();
    let want = big();
    for (at, len) in [(0, want.len()), (1, 100), (CHUNK_BYTES - 7, 20), (3 * CHUNK_BYTES, 2 * CHUNK_BYTES as usize)] {
        let mut a1 = vec![0; len];
        let mut a2 = vec![0; len];
        let n = d.read_at(f, at, &mut a1).unwrap();
        assert_eq!(d.stream_at(f, at, &mut a2).unwrap(), n);
        let end = (at as usize + len).min(want.len());
        assert_eq!(&a1[..n], &want[at as usize..end]);
        assert_eq!(a1, a2);
    }
    assert_eq!(d.read_at(f, want.len() as u64, &mut [0; 8]).unwrap(), 0);
    let mut r = [0; 8];
    assert_eq!(d.read_at(d.file(b"rustc").unwrap(), 0, &mut r).unwrap(), 5);
    assert_eq!(&r[..5], b"rustc");
    assert!(d.file(b"lib").is_none());
}

#[test]
fn a_cached_chunk_is_not_read_again_and_a_streamed_one_is() {
    let a = anchor();
    let m = device(&a);
    let mut d = open(&m, &a, 1, 1 << 20).unwrap();
    let f = d.file(b"lib/librustc_driver.so").unwrap();
    let mut buf = vec![0; 1000];
    d.read_at(f, 0, &mut buf).unwrap();
    let before = m.reads.get();
    d.read_at(f, 500, &mut buf).unwrap();
    assert_eq!(m.reads.get(), before, "the second read came from the cache");
    let held = d.cached();
    d.stream_at(f, CHUNK_BYTES * 2, &mut buf).unwrap();
    d.stream_at(f, CHUNK_BYTES * 2, &mut buf).unwrap();
    assert_eq!(d.cached(), held, "streaming keeps nothing");
    assert!(m.reads.get() >= before + 4, "each stream read the device");
}

#[test]
fn a_byte_changed_after_open_is_refused_and_never_cached() {
    let a = anchor();
    let m = device(&a);
    let mut d = open(&m, &a, 1, 1 << 20).unwrap();
    let f = d.file(b"lib/librustc_driver.so").unwrap();
    let data_at = (d.header.data_off + f.offset + CHUNK_BYTES + 9) as usize;
    m.img.borrow_mut()[data_at] ^= 0x40;
    let mut buf = vec![0xAA; 3 * CHUNK_BYTES as usize];
    assert_eq!(d.read_at(f, 0, &mut buf), Err(Error::Digest));
    assert_eq!(d.cached(), CHUNK_BYTES as usize, "only the good first chunk was kept");
    buf.fill(0xAA);
    assert_eq!(d.stream_at(f, 0, &mut buf), Err(Error::Digest));
    let bad = CHUNK_BYTES as usize..2 * CHUNK_BYTES as usize;
    assert!(buf[bad].iter().all(|b| *b == 0), "the bad chunk is zeroed in the caller's buffer");
    m.img.borrow_mut()[data_at] ^= 0x40;
    assert!(d.read_at(f, 0, &mut buf).is_ok(), "once the device is right again, the read is");
}

#[test]
fn the_cache_keeps_to_its_budget() {
    let a = anchor();
    let m = device(&a);
    let budget = 2 * CHUNK_BYTES as usize;
    let mut d = open(&m, &a, 1, budget).unwrap();
    let f = d.file(b"lib/librustc_driver.so").unwrap();
    let mut buf = vec![0; big().len()];
    d.read_at(f, 0, &mut buf).unwrap();
    assert!(d.cached() <= budget);
    assert_eq!(buf, big());
}
