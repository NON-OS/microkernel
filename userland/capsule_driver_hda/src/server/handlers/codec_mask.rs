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

//! OP_CODEC_MASK: the codecs that answered at reset, one bit an address.

use nonos_libc::ipc_send;

use crate::protocol::{
    encode_response_header, write_status, Request, CODEC_MASK_PAYLOAD_LEN, KERNEL_REPLY_ENDPOINT,
    RESP_HDR_LEN,
};
use crate::setup::Driver;

pub fn handle(driver: &Driver, req: &Request, tx: &mut [u8]) {
    // STATESTS is cleared once read at reset, so the mask the reset saw is
    // the one reported.
    let mask = driver.codec_mask & 0x7fff;
    encode_response_header(tx, req, (4 + CODEC_MASK_PAYLOAD_LEN) as u32);
    write_status(&mut tx[RESP_HDR_LEN..], 0);
    let o = RESP_HDR_LEN + 4;
    tx[o..o + 2].copy_from_slice(&mask.to_le_bytes());
    tx[o + 2..o + 4].copy_from_slice(&0u16.to_le_bytes());
    tx[o + 4..o + 8].copy_from_slice(&(mask.count_ones()).to_le_bytes());
    let _ = ipc_send(KERNEL_REPLY_ENDPOINT, &tx[..RESP_HDR_LEN + 12]);
}
