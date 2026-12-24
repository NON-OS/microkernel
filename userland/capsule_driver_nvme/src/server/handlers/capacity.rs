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

//! OP_CAPACITY: the size of the served namespace.

use crate::protocol::{
    encode_response_header, write_status, Request, CAPACITY_PAYLOAD_LEN, E_NODEV, RESP_HDR_LEN,
    STATUS_LEN,
};
use crate::server::error::reply_with_status;
use crate::setup::Driver;

/// The size is read again first, so one that changed is told as it is now
/// (recover::resize).
pub fn handle(driver: &mut Driver, req: &Request, tx: &mut [u8]) {
    crate::recover::resize::refresh(&driver.device, &mut driver.admin, &mut driver.io);
    let io = match driver.io.as_ref() {
        Some(i) => i,
        None => return reply_with_status(tx, req, E_NODEV),
    };
    let payload = STATUS_LEN + CAPACITY_PAYLOAD_LEN;
    encode_response_header(tx, req, payload as u32);
    write_status(&mut tx[RESP_HDR_LEN..], 0);
    tx[RESP_HDR_LEN + STATUS_LEN..RESP_HDR_LEN + STATUS_LEN + CAPACITY_PAYLOAD_LEN]
        .copy_from_slice(&io.capacity_sectors.to_le_bytes());
    let _ = crate::server::reply_to::send(&tx[..RESP_HDR_LEN + payload]);
}
