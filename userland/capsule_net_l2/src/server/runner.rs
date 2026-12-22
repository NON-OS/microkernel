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

//! net.l2 service loop: malformed requests get their errno, an op held to
//! services (op_rule.rs) E_PERM from any other caller, each op goes to its
//! handler, an unknown op gets E_BAD_OP.

use alloc::vec;

use nonos_libc::ipc_recv_from;

use crate::protocol::{
    parse, refused, E_BAD_OP, E_PERM, HDR_LEN, IPC_PAYLOAD_MAX, OP_ARP_RESOLVE, OP_GET_LINK,
    OP_GET_MAC, OP_HEALTHCHECK, OP_LIST_SENT, OP_POLL_FRAME, OP_SEND_FRAME, OP_SET_IP,
};

use super::authz::authorized_any;
use super::handlers;
use super::op_rule::held_to;
use super::respond::respond_status_only;

const SERVICE_INBOX: u64 = 0; // the per-process inbox of capsule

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
                let _ = respond_status_only(sender_pid, req.op, errno, req.request_id, &mut tx);
                continue;
            }
        };
        if held_to(req.op).is_some_and(|by| !authorized_any(sender_pid, by)) {
            let _ = respond_status_only(sender_pid, req.op, E_PERM, req.request_id, &mut tx);
            continue;
        }
        match req.op {
            OP_HEALTHCHECK => handlers::health::handle(sender_pid, &req, &mut tx),
            OP_GET_MAC => handlers::get_mac::handle(sender_pid, &req, &mut tx),
            OP_GET_LINK => handlers::get_link::handle(sender_pid, &req, &mut tx),
            OP_SEND_FRAME => handlers::send_frame::handle(sender_pid, &req, body, &mut tx),
            OP_POLL_FRAME => handlers::poll_frame::handle(sender_pid, &req, &mut tx),
            OP_ARP_RESOLVE => handlers::arp_resolve::handle(sender_pid, &req, body, &mut tx),
            OP_SET_IP => handlers::set_ip::handle(sender_pid, &req, body, &mut tx),
            OP_LIST_SENT => handlers::list_sent::handle(sender_pid, &req, body, &mut tx),
            _ => {
                let _ = respond_status_only(sender_pid, req.op, E_BAD_OP, req.request_id, &mut tx);
            }
        }
    }
}
