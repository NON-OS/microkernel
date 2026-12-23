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
//! Any bytes as what driver.spi0 answers the SPI HID driver with, read by
//! the driver as it ships (`spi/wire.rs`): a reply is taken only with the
//! magic of the wire and a payload length of at least its status that fits
//! in the bytes it came in; its data is then exactly the payload after the
//! status, given only for a status of 0, and any other status is handed up
//! as it came. A reply not taken is the wire I/O error.

#![no_main]

extern crate alloc;
// The wire calls driver.spi0 through nonos_libc; here that is this crate.
extern crate self as nonos_libc;

use libfuzzer_sys::fuzz_target;

/// The libc call `wire::call` makes, never reached here: no reply.
pub fn ipc_call(_: u64, _: &[u8], _: &mut [u8], _: u64) -> i64 {
    -1
}

#[path = "../../../capsule_driver_spi_hid/src/spi/wire.rs"]
mod wire;

use wire::{reply, E_IO, HDR_LEN, MAGIC};

fn word(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
}

fuzz_target!(|buf: &[u8]| {
    let payload = word(buf, 16).map_or(0, |p| p as usize);
    let framed = word(buf, 0) == Some(MAGIC) && payload >= 4 && HDR_LEN + payload <= buf.len();
    match reply(buf) {
        Ok(data) => {
            assert!(framed && word(buf, 20) == Some(0));
            assert_eq!(data, &buf[HDR_LEN + 4..HDR_LEN + payload]);
        }
        Err(s) if framed => {
            assert_eq!(Some(s as u32), word(buf, 20));
            assert_ne!(s, 0);
        }
        Err(s) => assert_eq!(s, E_IO),
    }
});
