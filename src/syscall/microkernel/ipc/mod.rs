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

//! The microkernel IPC syscalls: send, receive, call and reply in their
//! variants, service lookup and registration, pending reply tracking,
//! reply inboxes, `serve_one` and thread groups.

mod call;
mod enqueued_at;
mod inbox_name;
mod lookup;
mod payload_in;
mod pending_reply;
#[cfg(feature = "nonos-dev-attest")]
pub(crate) use pending_reply::server_of as waits_on;
mod recv;
mod thread_group;
pub(crate) use enqueued_at::enqueued_uptime;
mod recv_from;
mod recv_from_deliver;
mod recv_from_drain;
mod recv_inbox;
mod recv_meta;
mod recv_open;
mod recv_reply;
mod recv_req;
mod recv_take;
mod register;
mod register_allowed;
mod reply;
mod reply_deliver;
mod reply_dest;
mod reply_dest_facts;
mod reply_inbox;
mod reply_to;
mod send;
mod send_address;
mod send_caps;
mod send_caps_inbox;
mod send_redirect;
mod send_reply;
mod send_reply_inbox;
mod send_to_pid;
mod sender_pid;
mod serve_one;
mod wait_rule;

pub use call::sys_ipc_call;
pub use lookup::sys_service_lookup;
pub(crate) use pending_reply::clear_pid as release_pending_replies_for_pid;
pub(crate) use pending_reply::forget_dead as forget_dead_server;
pub(crate) use pending_reply::serving_now as serving_call_of;
pub use recv::sys_ipc_recv;
pub use recv_from::sys_ipc_recv_from;
pub use recv_req::sys_ipc_recv_req;
pub use register::sys_service_register;
pub use reply::sys_ipc_reply;
pub use reply_to::sys_ipc_reply_to;
pub use send::sys_ipc_send;
pub use send_to_pid::sys_ipc_send_to_pid;
pub use serve_one::sys_serve_one;
pub use thread_group::sys_thread_group;
