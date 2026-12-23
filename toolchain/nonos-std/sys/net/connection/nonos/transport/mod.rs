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

// Shared plumbing for the net backend: protocol constants, the syscall ABI
// stubs, the request/reply call, socket primitives, and the address and
// duration helpers. The std-facing socket types live in the sibling
// tcp_stream/, udp_socket/, tcp_listener and dns modules.

mod addr;
mod consts;
mod duration;
mod ephemeral;
mod err;
mod gai;
mod ipc;
mod peek;
mod sk_calls;
mod socket;
mod status;
mod syscall;

pub(crate) use addr::{accepted_peer, endpoint, unspecified, v4_parts};
pub(crate) use consts::{
    BODY, DNS_MAGIC, DNS_NAME, DNS_NOT_DIRECT, E_RX_EMPTY, MAX_PAYLOAD, OP_ACCEPT, OP_BIND,
    OP_CONNECT, OP_CONNECT_HOST, OP_LISTEN, OP_POLL, OP_RECV, OP_SEND, OP_SHUTDOWN,
};
pub(crate) use duration::{dur_to_ms, ms_to_dur};
pub(crate) use ephemeral::bind_port;
pub(crate) use err::{err, no, read_u32, TTL};
pub(crate) use gai::{asked_name, dns_error, octets, reached};
pub(crate) use ipc::{ipc, ipc_answer, status_error};
pub(crate) use peek::peek;
pub(crate) use sk_calls::{sk, sk_answer, sk_status, sk_timed};
pub(crate) use socket::{close, open_socket, owed_read, recv_numbered, send_timed, RECV_MAX};
pub(crate) use status::{lapsed, not_ready};
