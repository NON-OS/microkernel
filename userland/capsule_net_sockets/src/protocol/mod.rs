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

//! The net.sockets wire protocol: magic, op codes and error codes.

mod accept_body;
mod errno;
mod header;
mod ops;

pub use accept_body::{accept_body, read_accept, Peer};
pub use errno::{
    E_ALREADY_BOUND, E_BAD_ADDR, E_BAD_FAMILY, E_BAD_KIND, E_BAD_LEN, E_BAD_MAGIC, E_BAD_OP,
    E_BAD_VERSION, E_BAD_WAITER, E_CONN_REFUSED, E_NAME_REFUSED, E_NOT_BOUND, E_NOT_CONNECTED,
    E_NO_DNS, E_NO_HANDLE, E_NO_TRANSPORT, E_OK, E_ROUTE_REFUSED, E_RX_EMPTY, E_TABLE_FULL,
};
pub use header::MAGIC;
pub use ops::{
    OP_ACCEPT, OP_ARM, OP_BIND, OP_CLOSE, OP_CONNECT, OP_CONNECT_HOST, OP_CONNECT_HOST_NB,
    OP_CONNECT_NB, OP_GETSOCKOPT, OP_HEALTHCHECK, OP_LISTEN, OP_PEEK, OP_POLL, OP_RECV, OP_SEND,
    OP_SETSOCKOPT, OP_SHUTDOWN, OP_SOCKET, OP_UNWATCH, OP_WATCH,
};
