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

//! Any status and body as the reply driver.usb_msc0 sends the kernel, read
//! by the block calls of `src/hardware/usb_msc_capsule/io.rs` and the state
//! reply of `report.rs` as they ship, with only the transport stood in for:
//! a nonzero status is lifted as `status.rs` says; a geometry reply is
//! taken exactly when it holds its twelve bytes, its fields the bytes at
//! their places; a read takes only a reply of exactly the sectors asked and
//! leaves the buffer untouched otherwise; a write is refused before it is
//! sent unless it is of whole sectors within the driver's cap, and else
//! sends its sectors behind their place and count; a state reply is read
//! only when it holds the report, and its generation as `generation.rs`
//! says.

#![no_main]

extern crate alloc;

use std::cell::RefCell;

use libfuzzer_sys::fuzz_target;

thread_local! {
    static REPLY: RefCell<(i32, Vec<u8>)> = const { RefCell::new((0, Vec::new())) };
    static SENT: RefCell<Vec<(u16, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
}

mod services {
    pub mod lifecycle {
        pub mod transport {
            pub struct DecodedResponse<'a> {
                pub body: &'a [u8],
            }

            pub fn encode_request(
                _m: u32,
                _v: u16,
                op: u16,
                _f: u16,
                _id: u32,
                b: &[u8],
            ) -> Vec<u8> {
                [&op.to_le_bytes()[..], b].concat()
            }

            pub fn decode_v1_response(
                b: &[u8],
                _m: u32,
                _v: u16,
                _n: u32,
            ) -> Option<DecodedResponse<'_>> {
                Some(DecodedResponse { body: b })
            }
        }
    }
}

#[path = "../../../../src/hardware"]
mod hardware {
    #[path = "usb_msc_capsule"]
    pub mod usb_msc {
        pub mod error;
        mod generation;
        pub mod io;
        mod protocol;
        pub mod report;
        mod report_words;
        mod status;
        mod transport {
            /// Send `op` with `body`; the reply's data on status 0, as
            /// `transport.rs` gives it, without the wire.
            pub(super) fn round_trip(
                op: u16,
                body: &[u8],
            ) -> Result<Vec<u8>, super::error::DriverUsbMscError> {
                crate::SENT.with(|s| s.borrow_mut().push((op, body.to_vec())));
                let (status, reply) = crate::REPLY.with(|r| r.borrow().clone());
                super::status::lift(status).map(|()| reply)
            }
        }
    }

    /// The write as `src/hardware` reaches it, for the checks outside it.
    pub fn write_blocks(lba: u64, data: &[u8]) -> Result<(), usb_msc::error::DriverUsbMscError> {
        usb_msc::io::write_blocks(lba, data)
    }
}

#[path = "usb_msc_reply_check.rs"]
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
    let body = &body[..];
    REPLY.with(|r| *r.borrow_mut() = (status, body.to_vec()));
    SENT.with(|s| s.borrow_mut().clear());
    check::check(pick, size, status, body);
});
