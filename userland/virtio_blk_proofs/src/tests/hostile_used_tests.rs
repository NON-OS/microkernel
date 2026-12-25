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

//! A device that answers each of a run of requests at random: any used
//! index, descriptor, length and status, data written over only part of
//! the buffer, or no answer at all, on the legacy and the modern transport.
//! Each request ends within its budget; a read is served only on the entry
//! that answers it, and then holds the bytes the device wrote and zeros
//! past them, never a byte of an earlier request; and a queue the device
//! answered out of turn serves nothing until a reset.

use nonos_libc::{now, on_wait, Wake};

use super::model::{Rig, IRQ};
use crate::io::submit;
use crate::queue::{Direction, Fault};

struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.next().is_multiple_of(n)
    }
}

/// The bytes a modern device reports for one sector.
fn expect(dir: Direction) -> u32 {
    if dir == Direction::Read {
        513
    } else {
        1
    }
}

#[test]
fn a_hostile_device_is_answered_within_bounds_and_never_with_old_bytes() {
    // Served, failed, given up on, refused on a stalled queue.
    let mut seen = [0u32; 4];
    let mut d = Draw(0x0b1c_5eed_d15c_0001);
    for round in 0..4_000u32 {
        let rig = if d.one_in(2) { Rig::legacy() } else { Rig::modern() };
        let mut q = rig.queue();
        for n in 0..8u32 {
            let dir =
                [Direction::Read, Direction::Write, Direction::Flush][(d.next() % 3) as usize];
            let lba = d.next() % 8;
            let shape = d.next();
            let step = if shape & 1 == 0 { 1 } else { (d.next() % 4) as u16 };
            let id = if shape & 2 == 0 { 0 } else { d.next() as u32 % 3 };
            let len = if shape & 4 == 0 { expect(dir) } else { d.next() as u32 % 1025 };
            let status = if shape & 8 == 0 { 0 } else { d.next() as u8 % 3 };
            let silent = shape & 0x30 == 0;
            let wrote = (d.next() % 513) as usize;
            let tag = (n as u8).wrapping_mul(37) | 1;
            let (dev, posted, mut done) = (rig.clone(), rig.posted(), false);
            on_wait(move |timeout| {
                if done || silent {
                    return Wake { after_ms: timeout, fired: false };
                }
                done = true;
                (0..wrote).for_each(|at| dev.data.present8(at, tag));
                dev.used(posted.wrapping_add(step), id, len, status);
                Wake { after_ms: 0, fired: true }
            });
            let (before, t) = (q.stalled(), now());
            let got = submit(rig.transport(), &mut q, IRQ, dir, lba, 1);
            let took = now() - t;
            let at = format!("round {round}, request {n}");
            assert!(took <= dir.budget_ms(), "{at}: {took} ms");
            if before.is_some() {
                assert!(got.is_err(), "{at}: a stalled queue served a request");
                assert_eq!(q.stalled(), before, "{at}: a stall left without a reset");
                seen[3] += 1;
                continue;
            }
            if got.is_ok() {
                let fits = if rig.legacy { len != 0 } else { len == expect(dir) };
                assert!(!silent && step == 1 && id == 0 && fits && status == 0, "{at}: served");
                if dir == Direction::Read {
                    let mut out = [0x5a; 512];
                    assert!(q.take(&mut out), "{at}");
                    let (theirs, rest) = out.split_at(wrote.min(512));
                    assert!(theirs.iter().all(|&b| b == tag), "{at}: not the device's bytes");
                    assert!(rest.iter().all(|&b| b == 0), "{at}: an earlier request's bytes");
                }
                seen[0] += 1;
            } else if silent {
                seen[2] += 1;
            } else {
                seen[1] += 1;
            }
            if !silent && step != 1 && step != 0 {
                assert_eq!(q.stalled(), Some(Fault::Foreign), "{at}: index moved by {step}");
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 500), "outcomes reached: {seen:?}");
}
