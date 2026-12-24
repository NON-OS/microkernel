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

//! net.dhcp.client OP_LEASE_STATUS: a 22-byte body of state (3 bound, 1 not
//! yet, 2 a link with no lease after the wait, 0 no network card NØNOS can
//! start),
//! address, prefix, gateway, DNS, lease seconds and the bound NIC port.
//! OP_REACH: one byte, what the bound network is known to reach.
//! OP_WIFI: one byte, the Wi-Fi state autojoin last saw (no driver call).
//! OP_SIGN_IN: one byte, 1 when the network answers public names itself.

use crate::protocol::errno::{E_BAD_OP, E_OK};
use crate::protocol::ops::{MAGIC_NDHC, OP_LEASE_STATUS, OP_REACH, OP_SIGN_IN, OP_WIFI};
use crate::server::parse_req::Request;
use crate::server::respond::reply;
use crate::setup::card_wait::lease_state;
use crate::state;

pub fn dispatch(sender_pid: u32, req: &Request, tx: &mut [u8]) {
    match req.op {
        OP_LEASE_STATUS => lease_status(sender_pid, req, tx),
        OP_REACH => {
            let body = [crate::server::handlers::dns::reach_now::now() as u8];
            let _ = reply(sender_pid, MAGIC_NDHC, OP_REACH, E_OK, req.request_id, &body, tx);
        }
        OP_WIFI => {
            let body = [crate::autojoin::wifi_state::now()];
            let _ = reply(sender_pid, MAGIC_NDHC, OP_WIFI, E_OK, req.request_id, &body, tx);
        }
        OP_SIGN_IN => {
            let body = [crate::server::handlers::dns::reach_now::sign_in() as u8];
            let _ = reply(sender_pid, MAGIC_NDHC, OP_SIGN_IN, E_OK, req.request_id, &body, tx);
        }
        _ => {
            let _ = reply(sender_pid, MAGIC_NDHC, req.op, E_BAD_OP, req.request_id, &[], tx);
        }
    }
}

pub fn encode_body(body: &mut [u8; 22]) {
    let lease = state::lease();
    match lease {
        Some(l) if l.bound => {
            body[0] = lease_state(true, false, false);
            body[1..5].copy_from_slice(&l.ip);
            body[5] = l.prefix;
            body[6..10].copy_from_slice(&l.gw);
            body[10..14].copy_from_slice(&l.dns);
            body[14..18].copy_from_slice(&l.secs.to_le_bytes());
        }
        _ => {
            let no_card = crate::setup::no_card(nonos_libc::mk_uptime_ms());
            body[0] = lease_state(false, no_card, crate::iface::no_lease::overdue());
        }
    }
    // The bound interface port trails the lease so a panel can tell which NIC the
    // stack chose even when no address ever binds.
    body[18..22].copy_from_slice(&crate::setup::bound_port().to_le_bytes());
}

fn lease_status(sender_pid: u32, req: &Request, tx: &mut [u8]) {
    let mut body = [0u8; 22];
    encode_body(&mut body);
    let _ = reply(sender_pid, MAGIC_NDHC, OP_LEASE_STATUS, E_OK, req.request_id, &body, tx);
}
