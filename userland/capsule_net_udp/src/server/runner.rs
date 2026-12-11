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

//! `run`: the serve loop; receives a request, answers parse failures, and
//! dispatches HEALTHCHECK, BIND, UNBIND, SEND and RECV.

use alloc::vec;

use nonos_libc::ipc_recv_from;

use crate::protocol::{
    E_BAD_OP, IPC_PAYLOAD_MAX, OP_BIND, OP_HEALTHCHECK, OP_RECV, OP_SEND, OP_UNBIND,
};

use super::handlers;
use super::parse_req::{parse, refused, HDR_LEN};
use super::respond::respond;

const SERVICE_INBOX: u64 = 0;

pub fn run() -> ! {
    let rx_len = HDR_LEN + IPC_PAYLOAD_MAX;
    let tx_len = HDR_LEN + IPC_PAYLOAD_MAX;
    let mut rx = vec![0u8; rx_len];
    let mut tx = vec![0u8; tx_len];
    loop {
        let mut sender_pid: u32 = 0;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..rx_len], 0, &mut sender_pid, None);
        if n <= 0 || sender_pid == 0 {
            continue;
        }
        let len = n as usize;
        let (req, body) = match parse(&rx[..len]) {
            Ok(parsed) => parsed,
            Err(errno) => {
                let req = refused(&rx[..len]);
                let _ = respond(sender_pid, req.op, errno, req.request_id, 0, &mut tx);
                continue;
            }
        };
        match req.op {
            OP_HEALTHCHECK => handlers::health::handle(sender_pid, &req, &mut tx),
            OP_BIND => handlers::bind::handle(sender_pid, &req, body, &mut tx),
            OP_UNBIND => handlers::unbind::handle(sender_pid, &req, body, &mut tx),
            OP_SEND => handlers::send::handle(sender_pid, &req, body, &mut tx),
            OP_RECV => handlers::recv::handle(sender_pid, &req, body, &mut tx),
            _ => {
                let _ = respond(sender_pid, req.op, E_BAD_OP, req.request_id, 0, &mut tx);
            }
        }
    }
}
