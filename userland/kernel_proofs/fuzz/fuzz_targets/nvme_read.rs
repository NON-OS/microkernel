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

//! Any LBA size, MDTS and run of bad read replies from the NVMe driver
//! capsule, against the kernel's sector reads through
//! `src/hardware/nvme_capsule/client` as it ships, with only the transport,
//! the caller gate, the generation and the log stood in for: a read through
//! a namespace the client cannot address is refused; every capsule read is
//! of whole LBAs, at least one, no more than MDTS and the buffer allow; the
//! LBAs read are the ones the sectors touch, each once and in order; a read
//! taken holds the drive's bytes; and the first bad reply ends the read with
//! its error.

#![no_main]

extern crate alloc;

use std::cell::{Cell, RefCell};

use libfuzzer_sys::fuzz_target;

thread_local! {
    static DRIVE: RefCell<check::Drive> = RefCell::new(check::Drive::default());
    static GENERATION: Cell<u64> = const { Cell::new(0) };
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

mod log {
    macro_rules! quiet {
        ($($t:tt)*) => {{ let _ = format_args!($($t)*); }};
    }
    pub(crate) use quiet as warn;
}

#[path = "../../../../src/hardware/nvme_capsule"]
mod nvme {
    mod capability {
        pub(super) fn gate_call() -> Result<u32, super::error::DriverNvmeError> {
            Ok(1)
        }
    }
    mod state {
        pub struct Shared;
        impl Shared {
            pub fn generation(&self) -> u64 {
                crate::GENERATION.with(|g| g.get())
            }
        }
        pub fn shared_state() -> Shared {
            Shared
        }
    }
    pub mod error;
    mod protocol {
        mod header;
        mod ops;
        pub(super) use header::{
            IDENTIFY_CONTROLLER_PAYLOAD_LEN, IDENTIFY_NAMESPACE_PAYLOAD_LEN, MAX_RW_PAYLOAD_BYTES,
        };
        pub(super) use ops::{OP_CAPACITY, OP_IDENTIFY_CONTROLLER, OP_IDENTIFY_NAMESPACE};
        pub(super) use ops::{OP_READ_BLOCKS, OP_WRITE_BLOCKS};
        pub(super) fn encode_request(op: u16, _f: u16, _id: u32, body: &[u8]) -> Vec<u8> {
            [&op.to_le_bytes()[..], body].concat()
        }
    }
    pub mod client {
        mod identify_controller;
        mod identify_namespace;
        mod layout;
        mod lba_map;
        mod native;
        mod read;
        mod read_blocks;
        mod seq;
        mod status_map;
        mod transport {
            pub(super) struct ResponseBytes {
                pub status: i32,
                pub body: Vec<u8>,
            }
            type Got = Result<ResponseBytes, super::super::error::DriverNvmeError>;
            pub(super) fn round_trip(_request_id: u32, request: Vec<u8>) -> Got {
                let (status, body) = crate::DRIVE.with(|d| d.borrow_mut().answer(&request));
                Ok(ResponseBytes { status, body })
            }
        }
        pub use read_blocks::read_blocks;
    }
}

#[path = "nvme_read_check.rs"]
mod check;

fuzz_target!(|data: &[u8]| {
    let Some((&[ls, mdts, s0, s1, nsect], bad)) = data.split_first_chunk::<5>() else { return };
    // A new generation each run, so no layout is kept from the last drive.
    GENERATION.with(|g| g.set(g.get() + 1));
    check::run(ls, mdts, u64::from(u16::from_le_bytes([s0, s1])), usize::from(nsect), bad);
});
