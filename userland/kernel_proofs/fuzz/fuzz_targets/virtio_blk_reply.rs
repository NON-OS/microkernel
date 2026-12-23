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

//! Any status and body as the reply a virtio-blk driver capsule sends the
//! kernel, read by the client calls of `src/hardware/virtio_blk_capsule/client`
//! as they ship, with only the transport and the caller gate stood in for: a
//! nonzero status is lifted as `status_map.rs` says; a capacity reply is
//! taken exactly when it holds its eight bytes, and a serial only as exactly
//! twenty; a read takes only a reply of exactly the sectors asked and leaves
//! the buffer untouched otherwise; a read or write is refused before it is
//! sent unless it is of whole sectors within the cap, and else goes to the
//! instance asked with its place, count and sectors.

#![no_main]

extern crate alloc;

use std::cell::RefCell;

use libfuzzer_sys::fuzz_target;

thread_local! {
    static REPLY: RefCell<(i32, Vec<u8>)> = const { RefCell::new((0, Vec::new())) };
    static SENT: RefCell<Vec<(usize, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
}

mod services {
    pub mod lifecycle {
        pub mod transport {
            use core::sync::atomic::{AtomicU32, Ordering};

            pub fn next_request_id(seq: &AtomicU32) -> u32 {
                seq.fetch_add(1, Ordering::Relaxed)
            }
        }
    }
}

#[path = "../../../../src/hardware"]
mod hardware {
    #[path = "virtio_blk_capsule"]
    pub mod virtio_blk {
        mod capability {
            pub(super) fn gate_call() -> Result<u32, super::error::DriverBlkError> {
                Ok(1)
            }
        }
        pub mod error;
        mod protocol {
            mod header;
            mod ops;
            pub(super) use header::{MAX_RW_PAYLOAD_BYTES, SECTOR_SIZE};
            pub(super) use ops::{OP_CAPACITY, OP_READ_BLOCKS, OP_SERIAL, OP_WRITE_BLOCKS};
            pub(super) fn encode_request(op: u16, _f: u16, _id: u32, body: &[u8]) -> Vec<u8> {
                [&op.to_le_bytes()[..], body].concat()
            }
        }
        pub mod client {
            pub mod capacity;
            pub mod read_blocks;
            mod seq;
            pub mod serial;
            mod status_map;
            pub mod write_blocks;
            mod transport {
                pub(super) struct ResponseBytes {
                    pub status: i32,
                    pub body: Vec<u8>,
                }
                type Got = Result<ResponseBytes, super::super::error::DriverBlkError>;
                pub(super) fn round_trip(n: usize, _request_id: u32, request: Vec<u8>) -> Got {
                    crate::SENT.with(|s| s.borrow_mut().push((n, request)));
                    let (status, body) = crate::REPLY.with(|r| r.borrow().clone());
                    Ok(ResponseBytes { status, body })
                }
            }
        }
    }

    /// The write as `src/hardware` reaches it, for the checks outside it.
    pub fn write_blocks(
        n: usize,
        lba: u64,
        data: &[u8],
    ) -> Result<(), virtio_blk::error::DriverBlkError> {
        virtio_blk::client::write_blocks::write_blocks(n, lba, data)
    }
}

#[path = "virtio_blk_reply_check.rs"]
mod check;

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, size, s0, s1, s2, s3], body)) = data.split_first_chunk::<6>() else {
        return;
    };
    let status = if pick & 0x80 != 0 { i32::from_le_bytes([s0, s1, s2, s3]) } else { 0 };
    // Under bit 6 the reply is its bytes again and again to fill 1 to 64
    // sectors, and a read's buffer is sized to it, so the fuzzer reaches a
    // taken read without guessing a length.
    let sectors = usize::from(size % 64 + 1) * 512;
    let body: Vec<u8> = match pick & 0x40 != 0 {
        true => body.iter().chain(&[0]).copied().cycle().take(sectors).collect(),
        false => body.to_vec(),
    };
    REPLY.with(|r| *r.borrow_mut() = (status, body.clone()));
    SENT.with(|s| s.borrow_mut().clear());
    check::check(pick, size, status, &body);
});
