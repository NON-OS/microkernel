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

//! Any bytes as how a hostile virtio-blk device answers a run of requests:
//! for each, a read, write or flush of one sector, then the used entry the
//! device writes, whose index, descriptor, length and status the bytes
//! choose, on the legacy or the modern transport. A request succeeds only on
//! the one entry that answers it: the index moved by one, the head
//! descriptor, a length the transport allows and status OK. An index moved
//! out of turn or a foreign descriptor stalls the queue, and a stalled queue
//! serves nothing until a reset.

#![no_main]

use libfuzzer_sys::fuzz_target;
use virtio_blk_proofs::io::{submit, BlkError};
use virtio_blk_proofs::queue::{Direction, Fault};
use virtio_blk_proofs::tests::model::{Rig, IRQ};
use virtio_blk_proofs::tests::script::answer_once;

fn byte(data: &mut &[u8]) -> u8 {
    let Some((b, rest)) = data.split_first() else { return 0 };
    *data = rest;
    *b
}

fn dword(data: &mut &[u8]) -> u32 {
    u32::from_le_bytes([byte(data), byte(data), byte(data), byte(data)])
}

/// The bytes a modern device reports for one sector: the data and the
/// status byte for a read, the status byte alone otherwise.
fn expect(dir: Direction) -> u32 {
    if dir == Direction::Read {
        513
    } else {
        1
    }
}

fuzz_target!(|data: &[u8]| {
    let mut data = data;
    let legacy = byte(&mut data) & 1 == 1;
    let rig = if legacy { Rig::legacy() } else { Rig::modern() };
    let mut q = rig.queue();
    for _ in 0..8 {
        if data.is_empty() {
            break;
        }
        let dir =
            [Direction::Read, Direction::Write, Direction::Flush][byte(&mut data) as usize % 3];
        let lba = u64::from(byte(&mut data) % 8);
        let shape = byte(&mut data);
        let step = if shape & 1 == 0 { 1 } else { u16::from(byte(&mut data)) };
        let id = if shape & 2 == 0 { 0 } else { dword(&mut data) };
        let len = if shape & 4 == 0 { expect(dir) } else { dword(&mut data) };
        let status = if shape & 8 == 0 { 0 } else { byte(&mut data) };
        let before = q.stalled();
        let posted_before = rig.posted();
        answer_once(&rig, move |d| d.used(posted_before.wrapping_add(step), id, len, status));
        let got = submit(rig.transport(), &mut q, IRQ, dir, lba, 1);
        if before.is_some() {
            assert!(got.is_err(), "a stalled queue served a request");
            assert_eq!(q.stalled(), before, "a stall left without a reset");
            continue;
        }
        if got.is_ok() {
            let fits = if legacy { len != 0 } else { len == expect(dir) };
            assert!(
                step == 1 && id == 0 && fits && status == 0,
                "served {step} {id} {len} {status}"
            );
            assert_eq!(q.stalled(), None);
        }
        if step != 1 && step != 0 {
            assert_eq!(q.stalled(), Some(Fault::Foreign), "an index moved by {step} was taken");
            assert_eq!(got, Err(BlkError::Io));
        }
        if step == 1 && id != 0 {
            assert_eq!(q.stalled(), Some(Fault::Foreign), "descriptor {id} was taken");
        }
    }
});
