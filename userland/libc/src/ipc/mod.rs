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

mod call;
mod lookup;
mod recv;
mod recv_from;
mod recv_req;
mod register;
mod reply;
mod reply_to;
mod send;
mod send_to_pid;
mod serve_one;
mod slice;
mod slice_recv;

pub use call::{mk_ipc_call, mk_ipc_call_timeout};
pub use lookup::mk_service_lookup;
pub use recv::mk_ipc_recv;
pub use recv_from::{mk_ipc_recv_from, mk_ipc_recv_from_at, MK_IPC_NO_WAIT};
pub use recv_req::{mk_ipc_recv_req, IpcReqMeta, IPC_REQ_META_V1};
pub use register::mk_service_register;
pub use reply::mk_ipc_reply;
pub use reply_to::mk_ipc_reply_to;
pub use send::mk_ipc_send;
pub use send_to_pid::mk_ipc_send_to_pid;
pub use serve_one::mk_serve_one;
pub use slice::{ipc_call, ipc_reply, ipc_reply_to, ipc_send, ipc_send_to_pid};
pub use slice_recv::{ipc_recv, ipc_recv_from, ipc_recv_req};
