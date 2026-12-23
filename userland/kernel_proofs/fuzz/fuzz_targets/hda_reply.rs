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

//! Any status and body as the reply the HDA driver capsule sends the kernel,
//! read by the client calls of `src/hardware/hda_capsule/client` as they ship,
//! with only the transport and the caller gate stood in for: a nonzero status
//! is lifted as `status_map.rs` says; a reply is taken exactly when it holds
//! the bytes its call reads, and then every field is the bytes at its place;
//! a codec or stream list holds no more than its cap and no more than it
//! declares.

#![no_main]

extern crate alloc;

use std::cell::RefCell;

use libfuzzer_sys::fuzz_target;

thread_local! {
    static REPLY: RefCell<(i32, Vec<u8>)> = const { RefCell::new((0, Vec::new())) };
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

#[path = "../../../../src/hardware/hda_capsule"]
mod hda {
    mod capability {
        pub(super) fn gate_call() -> Result<u32, super::error::DriverHdaError> {
            Ok(1)
        }
    }
    pub mod error;
    mod protocol {
        mod header;
        mod ops;
        pub(super) use header::{
            CODEC_ENTRY_BYTES, CODEC_LIST_HEADER_BYTES, CODEC_MASK_PAYLOAD_LEN,
            CONTROLLER_INFO_PAYLOAD_LEN, MAX_CODECS, MAX_STREAMS, STREAM_ENTRY_BYTES,
            STREAM_LAYOUT_HEADER_BYTES,
        };
        pub(super) use ops::{OP_CODEC_LIST, OP_CODEC_MASK, OP_CONTROLLER_INFO, OP_STREAM_LAYOUT};
        pub(super) fn encode_request(_op: u16, _f: u16, _id: u32, _b: &[u8]) -> Vec<u8> {
            Vec::new()
        }
    }
    pub mod client {
        mod codec_list;
        mod codec_mask;
        mod controller_info;
        mod seq;
        mod status_map;
        mod stream_layout;
        mod transport {
            pub(super) struct ResponseBytes {
                pub status: i32,
                pub body: Vec<u8>,
            }
            type Got = Result<ResponseBytes, super::super::error::DriverHdaError>;
            pub(super) fn round_trip(_request_id: u32, _request: Vec<u8>) -> Got {
                let (status, body) = crate::REPLY.with(|r| r.borrow().clone());
                Ok(ResponseBytes { status, body })
            }
        }
        pub use codec_list::codec_list;
        pub use codec_mask::codec_mask;
        pub use controller_info::controller_info;
        pub use stream_layout::stream_layout;
    }
}

#[path = "hda_reply_check.rs"]
mod check;

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, s0, s1, s2, s3], body)) = data.split_first_chunk::<5>() else { return };
    let status = if pick & 0x80 != 0 { i32::from_le_bytes([s0, s1, s2, s3]) } else { 0 };
    REPLY.with(|r| *r.borrow_mut() = (status, body.to_vec()));
    check::check(pick, status, body);
});
