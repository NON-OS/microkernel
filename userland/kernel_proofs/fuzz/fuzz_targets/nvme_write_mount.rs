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

//! The kernel source the `nvme_write` fuzz target mounts, as `crate::hardware`:
//! the NVMe client of `src/hardware/nvme_capsule` as it ships, with only the
//! caller gate, the generation, the protocol framing and the transport stood
//! in for.

#[path = "../../../../src/hardware/nvme_capsule"]
pub mod nvme {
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
        mod write_blocks;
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
        pub(in crate::hardware) use write_blocks::write_blocks;
    }
}

/// The write as `src/hardware` reaches it, for the checks outside it.
pub fn write_blocks(sector: u64, data: &[u8]) -> Result<(), nvme::error::DriverNvmeError> {
    nvme::client::write_blocks(sector, data)
}
