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

//! `OP_LINK_STATUS`: the media status register's link bit, read live, as
//! one byte (1 up, 0 down). A state that differs from the one last said on
//! the console is said once (setup/link_said.rs).

use nonos_libc::slice::bytes::debug_line;

use crate::constants::regs::{MSR_LINK_BAD, REG_MSR};
use crate::protocol::{
    encode_response_header, write_status, Request, LINK_STATUS_PAYLOAD_LEN, RESP_HDR_LEN,
    STATUS_LEN,
};
use crate::server::error::{reply, reply_with_status};
use crate::setup::Driver;

pub fn handle(sender: u32, driver: &mut Driver, req: &Request, tx: &mut [u8]) {
    let link_up = match driver.pio.r8(REG_MSR) {
        Ok(v) => ((v & MSR_LINK_BAD) == 0) as u8,
        Err(_) => {
            reply_with_status(sender, tx, req, -5);
            return;
        }
    };
    if let Some(line) = driver.link_said.line(link_up == 1) {
        let _ = debug_line(line);
    }
    encode_response_header(tx, req, (STATUS_LEN + LINK_STATUS_PAYLOAD_LEN) as u32);
    write_status(&mut tx[RESP_HDR_LEN..], 0);
    tx[RESP_HDR_LEN + STATUS_LEN] = link_up;
    reply(sender, tx, RESP_HDR_LEN + STATUS_LEN + LINK_STATUS_PAYLOAD_LEN);
}
