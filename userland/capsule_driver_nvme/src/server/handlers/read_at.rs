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
//! OP_READ_AT, the kernel alone (server::medium_rule): a read whose data
//! the drive writes to an IOVA the kernel lent this driver for the call
//! (docs/kernel/tide-direct-read.md). The answer is a status alone; the
//! bytes are already where the kernel lent them from.

use crate::protocol::{Request, E_INVAL, E_MSGSIZE, E_NODEV, READ_AT_REQ_LEN, RW_HEADER_LEN};
use crate::server::error::reply_with_status;
use crate::setup::Driver;

pub fn handle(driver: &mut Driver, req: &Request, sender: u32, body: &[u8], tx: &mut [u8]) {
    let io = match driver.io.as_ref() {
        Some(i) => i,
        None => return reply_with_status(tx, req, E_NODEV),
    };
    if req.payload_len as usize != READ_AT_REQ_LEN {
        return reply_with_status(tx, req, E_MSGSIZE);
    }
    let (lba, nsectors) = match super::rw_parse::parse(body, io.capacity_sectors, io.max_sectors())
    {
        Ok(v) => v,
        Err(s) => return reply_with_status(tx, req, s),
    };
    let Some(iova) = body
        .get(RW_HEADER_LEN..READ_AT_REQ_LEN)
        .and_then(|b| b.try_into().ok())
        .map(u64::from_le_bytes)
    else {
        return reply_with_status(tx, req, E_INVAL);
    };
    driver.io_command(
        sender,
        tx,
        |io, regs, _| io.read_at(regs, lba, nsectors, iova),
        |tx, done| reply_with_status(tx, req, done.err().unwrap_or(0)),
    );
}
