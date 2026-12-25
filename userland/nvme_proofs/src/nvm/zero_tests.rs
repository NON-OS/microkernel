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

//! A read into the queue data buffer zeroes the bytes it takes before the
//! command goes out; a write, and a read to an address the kernel lent,
//! leave the buffer as it was.

use super::constants::DATA_BYTES;
use super::model::io_queue;
use super::IoQueue;
use crate::fake::registers;

const FULL: usize = DATA_BYTES as usize;
const PART: usize = 8 * 512;

fn fill(io: &IoQueue) {
    // SAFETY: the data buffer is DATA_BYTES long and no command is out.
    unsafe { core::ptr::write_bytes(io.data.user_va() as *mut u8, 0x77, FULL) };
}

fn buffer(io: &IoQueue) -> Vec<u8> {
    // SAFETY: as in `fill`, read back.
    unsafe { core::slice::from_raw_parts(io.data.user_va() as *const u8, FULL) }.to_vec()
}

#[test]
fn a_read_zeroes_the_bytes_it_takes_and_nothing_else_does() {
    nonos_libc::set_clock(1_000);
    // No completion comes for any of them.
    for (what, zeroed) in [("read", PART), ("write", 0), ("read_at", 0)] {
        let (regs, mut io) = (registers(), io_queue());
        fill(&io);
        let r = match what {
            "read" => io.transfer(regs, 0, 8, false),
            "write" => io.transfer(regs, 0, 8, true),
            _ => io.read_at(regs, 0, 8, 0x4000_0000),
        };
        assert!(r.is_err(), "{what}: answered with no completion");
        let got = buffer(&io);
        assert!(got[..zeroed].iter().all(|&b| b == 0), "{what}: left unzeroed");
        assert!(got[zeroed..].iter().all(|&b| b == 0x77), "{what}: zeroed past its bytes");
    }
}
