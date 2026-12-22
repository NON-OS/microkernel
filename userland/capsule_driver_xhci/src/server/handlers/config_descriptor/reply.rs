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

//! The reply to OP_GET_CONFIG_DESCRIPTOR: the bytes read.

use crate::dma::DmaRegion;
use crate::protocol::{
    encode_response_header, write_status, Request, CONFIG_DESCRIPTOR_REPLY_PREFIX, RESP_HDR_LEN,
    STATUS_LEN,
};

pub(super) fn reply_config(tx: &mut [u8], req: &Request, out: &DmaRegion, actual: usize) {
    let payload_len = (STATUS_LEN + CONFIG_DESCRIPTOR_REPLY_PREFIX + actual) as u32;
    encode_response_header(tx, req, payload_len);
    write_status(&mut tx[RESP_HDR_LEN..], 0);
    let o = RESP_HDR_LEN + STATUS_LEN;
    tx[o..o + 2].copy_from_slice(&(actual as u16).to_le_bytes());
    tx[o + 2..o + CONFIG_DESCRIPTOR_REPLY_PREFIX].fill(0);
    let at = o + CONFIG_DESCRIPTOR_REPLY_PREFIX;
    out.copy_to(&mut tx[at..at + actual]);
    crate::server::reply::send(&tx[..RESP_HDR_LEN + payload_len as usize]);
}
