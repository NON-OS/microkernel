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

//! net.dhcp service loop: answers malformed requests with their errno, refuses
//! lease-changing ops with E_PERM to callers `may_change_lease` rejects.

use alloc::vec;

use nonos_libc::{ipc_recv_from, slice::service::service_lookup_into};

use crate::protocol::{
    E_BAD_OP, E_PERM, OP_HEALTHCHECK, OP_LEASE_RELEASE, OP_LEASE_RENEW, OP_LEASE_REQUEST,
    OP_LEASE_STATUS,
};

use super::handlers;
use super::lease_admin::may_change_lease;
use super::parse_req::{parse, refused, HDR_LEN};
use super::respond::respond;

const SERVICE_INBOX: u64 = 0;
const RX_LEN: usize = HDR_LEN + 256;
const TX_LEN: usize = HDR_LEN + 256;

pub fn run() -> ! {
    let mut rx = vec![0u8; RX_LEN];
    let mut tx = vec![0u8; TX_LEN];
    loop {
        let mut sender_pid: u32 = 0;
        let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..RX_LEN], 0, &mut sender_pid, None);
        if n <= 0 || sender_pid == 0 {
            continue;
        }
        let len = n as usize;
        let (req, _body) = match parse(&rx[..len]) {
            Ok(parsed) => parsed,
            Err(errno) => {
                let req = refused(&rx[..len]);
                let _ = respond(sender_pid, req.op, errno, req.request_id, 0, &mut tx);
                continue;
            }
        };
        let changes_lease = matches!(req.op, OP_LEASE_REQUEST | OP_LEASE_RENEW | OP_LEASE_RELEASE);
        if changes_lease && !may_change_lease(sender_pid, service_pid) {
            let _ = respond(sender_pid, req.op, E_PERM, req.request_id, 0, &mut tx);
            continue;
        }
        match req.op {
            OP_HEALTHCHECK => handlers::health::handle(sender_pid, &req, &mut tx),
            OP_LEASE_REQUEST => handlers::lease_request::handle(sender_pid, &req, &mut tx),
            OP_LEASE_STATUS => handlers::lease_status::handle(sender_pid, &req, &mut tx),
            OP_LEASE_RENEW => handlers::lease_renew::handle(sender_pid, &req, &mut tx),
            OP_LEASE_RELEASE => handlers::lease_release::handle(sender_pid, &req, &mut tx),
            _ => {
                let _ = respond(sender_pid, req.op, E_BAD_OP, req.request_id, 0, &mut tx);
            }
        }
    }
}

/// The pid the service registry names for `name`, looked up on every
/// request so a restarted service is recognised at once.
fn service_pid(name: &[u8]) -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}
