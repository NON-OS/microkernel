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

//! A namespace that changes under the driver: a block past a shrunk end is
//! answered LBA Out of Range and the size read again; a size grown is taken
//! when it is read again for the kernel; another block size, or none, takes
//! the queue; each said once in plain words. A drive pulled out is taken as
//! gone before any command, so no read of the size waits on it.

use nonos_libc::logged;

use super::resize::{change, refresh, Change};
use super::server::Server;
use crate::admin::NamespaceIdentity;
use crate::fake::{set_register, up};
use crate::protocol::device_status;

const QUEUE_BLOCKS: u64 = 1 << 20;

fn ns(size_lba: u64, lba_size: u32, metadata_size: u16) -> NamespaceIdentity {
    NamespaceIdentity { size_lba, lba_size, metadata_size, ..NamespaceIdentity::absent() }
}

fn said_since(from: usize, words: &str) -> usize {
    logged()[from..].iter().filter(|l| l.contains(words)).count()
}

#[test]
fn the_page_read_again_says_same_resized_or_gone() {
    assert_eq!(change(100, 512, &ns(100, 512, 0)), Change::Same);
    assert_eq!(change(100, 512, &ns(60, 512, 0)), Change::Resized(100, 60));
    assert_eq!(change(100, 512, &ns(400, 512, 0)), Change::Resized(100, 400));
    for gone in [ns(0, 512, 0), ns(100, 4096, 0), ns(100, 512, 8)] {
        assert_eq!(change(100, 512, &gone), Change::Gone);
    }
}

#[test]
fn a_block_past_a_shrunk_end_reads_the_size_again_and_says_it() {
    let mut s = Server::new(up());
    s.fake.borrow_mut().ns_blocks = 1000;
    // LBA Out of Range, Do Not Retry.
    s.fake.borrow_mut().fail = vec![(1, 0x8000 | (0x80 << 1))];
    let from = logged().len();
    let r = s.read(None);
    assert_eq!(r.status, Err(device_status(0, 0x80)));
    let io = s.io.as_ref().expect("the queue serves on");
    assert_eq!(io.capacity_sectors, 1000, "the new end is taken");
    let line = "namespace 1 changed size, from 1048576 to 1000 blocks of 512 bytes";
    assert_eq!(said_since(from, line), 1, "{:?}", &logged()[from..]);
}

#[test]
fn a_size_grown_is_taken_when_read_again_for_the_kernel() {
    let mut s = Server::new(up());
    s.fake.borrow_mut().ns_blocks = QUEUE_BLOCKS * 2;
    let from = logged().len();
    refresh(&s.device, &mut s.admin, &mut s.io);
    assert_eq!(s.io.as_ref().map(|io| io.capacity_sectors), Some(QUEUE_BLOCKS * 2));
    assert_eq!(said_since(from, "changed size, from 1048576 to 2097152 blocks"), 1);
    let from = logged().len();
    refresh(&s.device, &mut s.admin, &mut s.io);
    assert_eq!(said_since(from, "changed size"), 0, "the same size says nothing");
}

#[test]
fn a_namespace_formatted_to_another_block_size_takes_the_queue() {
    let mut s = Server::new(up());
    s.fake.borrow_mut().ns_lba_shift = 12;
    let from = logged().len();
    refresh(&s.device, &mut s.admin, &mut s.io);
    assert!(s.io.is_none(), "4096-byte blocks under a 512-byte queue");
    assert_eq!(said_since(from, "is gone from the disk or was formatted anew"), 1);
}

#[test]
fn a_pulled_drive_is_taken_as_gone_with_no_command_sent() {
    let mut s = Server::new(up());
    // The bus reads all ones where nothing answers; the fake writes CSTS
    // on a clock read, and none comes before this one.
    s.fake.borrow_mut().gone = true;
    set_register(s.device.regs, 0x1c, u32::MAX);
    let (from, sent) = (logged().len(), s.fake.borrow().admin_seen.len());
    refresh(&s.device, &mut s.admin, &mut s.io);
    assert!(s.io.is_none());
    assert_eq!(s.fake.borrow().admin_seen.len(), sent, "no admin command to a drive gone");
    assert_eq!(said_since(from, "the disk is gone (pulled out or without power)"), 1);
}
