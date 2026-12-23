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
//! Any bytes as the body of a read or write a client sends driver.ahci0, and
//! any disk size, through the one parser of that body as the driver ships
//! it (`server/handlers/rw_parse.rs`): a body shorter than its header is the
//! size error; a count of no sectors or more than one command moves, or a
//! span that wraps, is the argument error; a span past the disk is the range
//! error; and only then are the LBA and count those at their offsets.

#![no_main]

use ahci_link_proofs::protocol::{E_INVAL, E_MSGSIZE, E_NXIO, RW_HEADER_LEN};
use libfuzzer_sys::fuzz_target;

/// The paths the parser names its constants and errors by.
mod constants {
    pub mod ata {
        pub use ahci_link_proofs::constants::ata::MAX_SECTORS;
    }
}
mod protocol {
    pub use ahci_link_proofs::protocol::*;
}

#[path = "../../../capsule_driver_ahci/src/server/handlers/rw_parse.rs"]
mod rw_parse;

fuzz_target!(|data: &[u8]| {
    let Some((cap, body)) = data.split_first_chunk::<8>() else { return };
    let capacity = u64::from_le_bytes(*cap) >> (cap[0] & 63);
    let want = if body.len() < RW_HEADER_LEN {
        Err(E_MSGSIZE)
    } else {
        let lba = u64::from_le_bytes(body[..8].try_into().unwrap_or_default());
        let count = u32::from_le_bytes([body[8], body[9], body[10], body[11]]);
        match lba.checked_add(u64::from(count)) {
            _ if count == 0 || count > constants::ata::MAX_SECTORS => Err(E_INVAL),
            None => Err(E_INVAL),
            Some(last) if last > capacity => Err(E_NXIO),
            Some(_) => Ok((lba, count)),
        }
    };
    assert_eq!(rw_parse::parse(body, capacity), want);
});
