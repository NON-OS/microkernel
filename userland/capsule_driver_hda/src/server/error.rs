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

//! Replies that carry only a status word.

use nonos_libc::ipc_send;

use crate::protocol::{
    encode_response_header, write_status, KERNEL_REPLY_ENDPOINT, RESP_HDR_LEN, STATUS_LEN,
};

pub fn reply_with_status(tx: &mut [u8], req: &crate::protocol::Request, status: i32) {
    encode_response_header(tx, req, STATUS_LEN as u32);
    write_status(&mut tx[RESP_HDR_LEN..], status);
    let _ = ipc_send(KERNEL_REPLY_ENDPOINT, &tx[..RESP_HDR_LEN + STATUS_LEN]);
}
