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

//! net.tcp dispatch: LISTEN, ACCEPT, CONNECT, SEND, RECV, CLOSE, SHUTDOWN, STATE,
//! POLL, WATCH, UNWATCH and ARM to their handlers, any other op gets E_BAD_OP.

use crate::protocol::tcp::{
    E_BAD_OP, MAGIC_NTCP, OP_ACCEPT, OP_ARM, OP_CLOSE, OP_CONNECT, OP_LISTEN, OP_POLL, OP_RECV,
    OP_SEND, OP_SHUTDOWN, OP_STATE, OP_UNWATCH, OP_WATCH,
};
use crate::server::parse_req::Request;
use crate::server::respond::reply;

use super::{accept, close, connect, listen, poll, recv, send, state, watch};

pub fn dispatch(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    match req.op {
        OP_LISTEN => listen::handle(sender_pid, req, body, tx),
        OP_ACCEPT => accept::handle(sender_pid, req, body, tx),
        OP_CONNECT => connect::handle(sender_pid, req, body, tx),
        OP_SEND => send::handle(sender_pid, req, body, tx),
        OP_RECV => recv::handle(sender_pid, req, body, tx),
        OP_CLOSE => close::handle(sender_pid, req, body, tx),
        OP_SHUTDOWN => close::shutdown(sender_pid, req, body, tx),
        OP_STATE => state::handle(sender_pid, req, body, tx),
        OP_POLL => poll::handle(sender_pid, req, body, tx),
        OP_WATCH => watch::handle_watch(sender_pid, req, body, tx),
        OP_UNWATCH => watch::handle_unwatch(sender_pid, req, body, tx),
        OP_ARM => watch::handle_arm(sender_pid, req, body, tx),
        _ => {
            let _ = reply(sender_pid, MAGIC_NTCP, req.op, E_BAD_OP, req.request_id, &[], tx);
        }
    }
}
