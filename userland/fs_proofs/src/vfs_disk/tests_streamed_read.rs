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

//! A read of a streamed entry through the store is filled to what it asks
//! or to the end (`capsule_vfs/src/store/fdtable/read.rs`), as a read of a
//! loaded entry is. One device request is under half what a reader asks,
//! and a reader takes a short read for the end of the file:
//! the installer found a streamed capsule cut at its first request and
//! left it out.

use super::blk::load::{Load, Step};
use super::fixture::{image, install, Layout};
use crate::vfs_protocol::MAX_DATA_BYTES;
use crate::vfs_store::{OpenMode, Store};

const ELF: &str = "/capsules/shield_vectors.elf";
const PID: u32 = 7;

fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 13 + i / 509).to_le_bytes()[0]).collect()
}

/// A store holding `bytes` streamed at `ELF`, and a handle on it.
fn opened(bytes: &[u8]) -> (Store, u32) {
    install(&image(&[(ELF, bytes)], Layout::Installer));
    let mut load = Load::begin().expect("a store");
    let staged = loop {
        match load.step_for(8) {
            Step::More => {}
            Step::Done(staged, 0) => break staged,
            Step::Done(_, refused) => panic!("{refused} refused"),
            Step::Failed(e) => panic!("load failed: {e:?}"),
        }
    };
    assert!(staged[0].streamed.is_some(), "the entry is streamed");
    let mut s = Store::new();
    s.adopt_staged(staged);
    let fd = s.open(ELF, PID, OpenMode::READ).expect("opens");
    (s, fd)
}

#[test]
fn a_streamed_read_is_filled_to_what_it_asks() {
    let elf = pattern(200_000);
    let (mut s, fd) = opened(&elf);
    let most = MAX_DATA_BYTES as usize;
    let first = s.read(fd, PID, most).expect("read");
    assert_eq!(first, &elf[..most]);
    let second = s.read(fd, PID, most).expect("read");
    assert_eq!(second, &elf[most..2 * most]);
}

#[test]
fn reading_to_a_short_read_gives_the_whole_entry() {
    let elf = pattern(200_000);
    let (mut s, fd) = opened(&elf);
    let mut got = Vec::new();
    loop {
        let chunk = s.read(fd, PID, MAX_DATA_BYTES as usize).expect("read");
        got.extend_from_slice(&chunk);
        if chunk.len() < MAX_DATA_BYTES as usize {
            break;
        }
    }
    assert_eq!(got, elf);
    assert_eq!(s.read(fd, PID, 10).expect("at the end"), Vec::<u8>::new());
}

#[test]
fn a_read_at_an_offset_past_one_request_is_whole() {
    let elf = pattern(100_000);
    let (mut s, fd) = opened(&elf);
    let window = s.read_at(fd, PID, 33_000, 60_000).expect("read");
    assert_eq!(window, &elf[33_000..93_000]);
    let tail = s.read_at(fd, PID, 90_000, 60_000).expect("read");
    assert_eq!(tail, &elf[90_000..]);
    assert_eq!(s.read_at(fd, PID, 100_000, 10).expect("at the end"), Vec::<u8>::new());
    assert_eq!(s.read_at(fd, PID, 150_000, 10).expect("past the end"), Vec::<u8>::new());
}
