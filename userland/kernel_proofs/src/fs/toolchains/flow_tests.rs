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

//! A read as the kernel makes it, over a disk held in memory with real
//! BLAKE3 chunk hashes (flow_world.rs): a range over two chunks, a chunk
//! and a table changed after boot and changed hashes (EBADMSG, for the
//! boot), a read past the body, and a hostile start that never reaches
//! the disk (EIO).

use std::ops::Range;

use super::flow_world::{world, World, BADMSG, BODY, INVAL, IO};
use super::read_rule::{CHUNK, MAX_READ};

impl World {
    pub(super) fn body(&self, i: usize, r: Range<u64>) -> Vec<u8> {
        let s = self.starts[i];
        self.disk.borrow()[(s + r.start) as usize..(s + r.end) as usize].to_vec()
    }

    /// Changes byte `at` of bundle `i`, as a driver that owns the disk can.
    pub(super) fn poke(&self, i: usize, at: u64) {
        self.disk.borrow_mut()[(self.starts[i] + at) as usize] ^= 0xff;
    }
}

#[test]
fn a_range_over_two_chunks_answers_the_bytes_of_the_body() {
    let w = world();
    let r = CHUNK - 10..CHUNK + 20;
    assert_eq!(w.read(0, r.start, 30), Ok(w.body(0, r)));
    assert_eq!(w.read(0, BODY[0] - 1, 1), Ok(w.body(0, BODY[0] - 1..BODY[0])));
    assert_eq!(w.read(1, 0, BODY[1]), Ok(w.body(1, 0..BODY[1])));
}

#[test]
fn a_read_past_the_body_is_einval_and_reads_nothing() {
    let w = world();
    assert_eq!(w.read(0, BODY[0], 1), Err(INVAL));
    assert_eq!(w.read(0, BODY[0] - 1, 2), Err(INVAL));
    assert_eq!(w.read(0, 0, 0), Err(INVAL));
    assert_eq!(w.read(0, 0, MAX_READ + 1), Err(INVAL));
    assert_eq!(w.read(0, u64::MAX, 1), Err(INVAL));
    assert_eq!(w.reads.get(), 0, "a refused range reached the disk");
}

#[test]
fn a_chunk_changed_after_boot_refuses_its_bundle_alone() {
    let w = world();
    assert!(w.read(0, 0, 10).is_ok(), "chunk 0 read and held");
    w.poke(0, 2 * CHUNK + 5);
    assert_eq!(w.read(0, 2 * CHUNK, 10), Err(BADMSG));
    assert_eq!(w.read(0, 0, 10), Err(BADMSG), "a held chunk of a refused bundle served");
    w.poke(0, 2 * CHUNK + 5);
    assert_eq!(w.read(0, 2 * CHUNK, 10), Err(BADMSG), "a refusal undone by the disk");
    assert_eq!(w.read(1, 0, 10), Ok(w.body(1, 0..10)), "the other bundle refused");
}

#[test]
fn a_table_changed_after_boot_is_eio() {
    let w = world();
    assert!(w.read(0, CHUNK, 10).is_ok(), "the hashes read and held");
    w.poke(0, 40);
    assert_eq!(w.read(0, 0, 128), Err(BADMSG));
    assert_eq!(w.read(0, CHUNK, 10), Err(BADMSG));
}

#[test]
fn changed_hashes_refuse_the_bundle_at_its_first_read() {
    let w = world();
    w.poke(0, BODY[0].div_ceil(4096) * 4096 + 3);
    assert_eq!(w.read(0, 0, 10), Err(BADMSG));
    w.poke(0, BODY[0].div_ceil(4096) * 4096 + 3);
    assert_eq!(w.read(0, 0, 10), Err(BADMSG), "a refusal undone by the disk");
}

#[test]
fn a_run_past_the_partition_never_reaches_the_disk() {
    let w = world();
    for start in [u64::MAX, u64::MAX - CHUNK, w.starts[1] + 4096 * 3] {
        assert_eq!(w.fetch(start, &(0..CHUNK)), Err(IO), "start {start}");
    }
    assert_eq!(w.reads.get(), 0, "a hostile start read the disk");
}
