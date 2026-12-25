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

//! net.dns service loop: malformed requests get their errno, the route check
//! runs before any handler, then the op is dispatched.

use alloc::vec;

use nonos_libc::ipc_recv_from;

use crate::protocol::{
    E_BAD_OP, IPC_PAYLOAD_MAX, OP_FLUSH_CACHE, OP_HEALTHCHECK, OP_RESOLVE_A, OP_RESOLVE_AAAA,
    OP_SET_UPSTREAM,
};

use super::handlers;
use super::parse_req::{parse, refused, HDR_LEN};
use super::respond::respond;
use super::route_chosen::lookup_allowed;
use crate::state::{upstream, NO_UPSTREAM};

const SERVICE_INBOX: u64 = 0;

pub fn run() -> ! {
    let mut rx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut tx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    loop {
        let mut sender_pid = 0u32;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], 0, &mut sender_pid, None);
        if n <= 0 || sender_pid == 0 {
            continue;
        }
        let (req, body) = match parse(&rx[..n as usize]) {
            Ok(parsed) => parsed,
            Err(errno) => {
                let req = refused(&rx[..n as usize]);
                let _ = respond(sender_pid, req.op, errno, req.request_id, 0, &mut tx);
                continue;
            }
        };
        if let Err(errno) = lookup_allowed(req.op) {
            let _ = respond(sender_pid, req.op, errno, req.request_id, 0, &mut tx);
            continue;
        }
        /* A lookup with no resolver yet asks the lease again: net.dns may have
         * started before the network handed one out. */
        if matches!(req.op, OP_RESOLVE_A | OP_RESOLVE_AAAA) && upstream() == NO_UPSTREAM {
            crate::dhcp_upstream::apply();
        }
        match req.op {
            OP_HEALTHCHECK => handlers::health::handle(sender_pid, &req, &mut tx),
            OP_RESOLVE_A => handlers::resolve_a::handle(sender_pid, &req, body, &mut tx),
            OP_RESOLVE_AAAA => handlers::resolve_aaaa::handle(sender_pid, &req, body, &mut tx),
            OP_FLUSH_CACHE => handlers::flush::handle(sender_pid, &req, &mut tx),
            OP_SET_UPSTREAM => handlers::upstream::handle(sender_pid, &req, body, &mut tx),
            _ => {
                let _ = respond(sender_pid, req.op, E_BAD_OP, req.request_id, 0, &mut tx);
            }
        }
    }
}
