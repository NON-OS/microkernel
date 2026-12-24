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

//! What a read of a streamed entry costs the one vfs thread, and what it
//! answers when the device fails (`capsule_vfs/src/store/fdtable/read.rs`).
//! A read is filled to what it asks, because every reader takes a short
//! read for the end of the file, so the hold is bounded by what one request
//! may ask: three device requests for a plain read, seventeen for the
//! largest read at an offset. A failed device read is EIO, as any is.

use nonos_libc::{disk, store_reads};

use super::blk::load::{Load, Step};
use super::fixture::{image, install, Layout};
use crate::map_store_err;
use crate::server::read::AT_MAX_BYTES;
use crate::vfs_protocol::{EIO, MAX_DATA_BYTES};
use crate::vfs_store::{OpenMode, Store, StoreError};

const ELF: &str = "/capsules/shield_vectors.elf";
const PID: u32 = 7;

/// A store holding `len` bytes streamed at `ELF`, and a handle on it.
fn opened(len: usize) -> (Store, u32, Vec<u8>) {
    let elf: Vec<u8> = (0..len).map(|i| (i * 31 + i / 997).to_le_bytes()[0]).collect();
    install(&image(&[(ELF, &elf)], Layout::Installer));
    let mut load = Load::begin().expect("a store");
    let staged = loop {
        match load.step_for(8) {
            Step::More => {}
            Step::Done(staged, 0) => break staged,
            Step::Done(_, refused) => panic!("{refused} refused"),
            Step::Failed(e) => panic!("load failed: {e:?}"),
        }
    };
    let mut s = Store::new();
    s.adopt_staged(staged);
    let fd = s.open(ELF, PID, OpenMode::READ).expect("opens");
    (s, fd, elf)
}

/// The device requests one read takes, and what it answered.
fn counted(s: &mut Store, fd: u32, at: u64, max: u32) -> (usize, usize) {
    let before = store_reads();
    let got = s.read_at(fd, PID, at, max as usize).expect("read");
    (store_reads() - before, got.len())
}

#[test]
fn a_plain_read_holds_the_server_for_three_device_requests() {
    let (mut s, fd, _) = opened(1 << 20);
    assert_eq!(counted(&mut s, fd, 0, MAX_DATA_BYTES), (3, MAX_DATA_BYTES as usize));
    // Off a sector boundary the span still takes three.
    assert_eq!(counted(&mut s, fd, 700, MAX_DATA_BYTES), (3, MAX_DATA_BYTES as usize));
}

#[test]
fn the_largest_read_at_an_offset_holds_it_for_seventeen() {
    let (mut s, fd, _) = opened(1 << 20);
    assert_eq!(counted(&mut s, fd, 0, AT_MAX_BYTES), (17, AT_MAX_BYTES as usize));
    assert_eq!(counted(&mut s, fd, 700, AT_MAX_BYTES), (17, AT_MAX_BYTES as usize));
}

#[test]
fn a_failed_device_read_is_eio_and_moves_nothing() {
    let (mut s, fd, elf) = opened(200_000);
    let first = s.read(fd, PID, 1000).expect("read");
    assert_eq!(first, &elf[..1000]);
    disk::fail_reads(-5);
    let failed = s.read(fd, PID, MAX_DATA_BYTES as usize);
    assert!(matches!(failed, Err(StoreError::Io)), "{failed:?}");
    assert_eq!(map_store_err(StoreError::Io), EIO);
    // The device is back: the read goes on from where the failed one began.
    install(&image(&[(ELF, &elf)], Layout::Installer));
    let next = s.read(fd, PID, 1000).expect("read");
    assert_eq!(next, &elf[1000..2000]);
}
