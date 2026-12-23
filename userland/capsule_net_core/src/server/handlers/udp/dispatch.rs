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

//! net.udp dispatch: BIND, UNBIND, SEND, RECV, POLL, WATCH, UNWATCH and ARM to
//! their handlers, any other op gets E_BAD_OP. A BIND or a RECV off the
//! Direct route is E_REFUSED before its handler runs (route_gate.rs), and
//! the reap unbinds every port there.

use crate::protocol::udp::{
    E_BAD_OP, E_REFUSED, MAGIC_NUDP, OP_ARM, OP_BIND, OP_POLL, OP_RECV, OP_SEND, OP_UNBIND,
    OP_UNWATCH, OP_WATCH,
};
use crate::server::handlers::tcp::listen::route;
use crate::server::parse_req::Request;
use crate::server::respond::reply;

use super::route_gate::clear_send_allowed;
use super::{bind, poll, recv, send, unbind, watch};

pub fn dispatch(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    match req.op {
        OP_BIND if !clear_send_allowed(route()) => {
            let _ = reply(sender_pid, MAGIC_NUDP, OP_BIND, E_REFUSED, req.request_id, &[], tx);
        }
        OP_BIND => bind::handle(sender_pid, req, body, tx),
        OP_UNBIND => unbind::handle(sender_pid, req, body, tx),
        OP_SEND => send::handle(sender_pid, req, body, tx),
        OP_RECV if !clear_send_allowed(route()) => {
            let _ = reply(sender_pid, MAGIC_NUDP, OP_RECV, E_REFUSED, req.request_id, &[], tx);
        }
        OP_RECV => recv::handle(sender_pid, req, body, tx),
        OP_POLL => poll::handle(sender_pid, req, body, tx),
        OP_WATCH => watch::handle_watch(sender_pid, req, body, tx),
        OP_UNWATCH => watch::handle_unwatch(sender_pid, req, body, tx),
        OP_ARM => watch::handle_arm(sender_pid, req, body, tx),
        _ => {
            let _ = reply(sender_pid, MAGIC_NUDP, req.op, E_BAD_OP, req.request_id, &[], tx);
        }
    }
}
