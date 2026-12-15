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

//! Endpoint IPC over the tables of the capability core, pure: `send`, `receive`
//! and `reply` as `Formal.Cap` `send`, `sendBlock`, `recv`, `recvBlock`
//! and `reply` steps state them. A send meets a receiver blocked on the
//! endpoint or blocks; a receive takes a blocked sender or blocks; a call
//! leaves the caller waiting and gives the receiver a one-shot reply right,
//! and a server that owes a reply gives it before it receives again. Each
//! endpoint queues its waiters first in, first out, so a send or receive
//! costs the same however many threads the machine runs.

mod cancel;
mod fresh;
mod meet;
mod notify;
mod reply;
mod rule;
mod transfer;
mod types;

pub use cancel::{cancel_gone, unlink};
pub use notify::{signal, wait, Notes, RIGHT_SIGNAL, RIGHT_WAIT};
pub use reply::reply;
pub use rule::{receive, send};
pub use transfer::transfer;
pub use types::{
    ix, Delivered, Ipc, IpcError, Msg, Queue, Received, Sent, TState, MSG_WORDS, NO_TABLE,
    OBJ_INDEX_BITS, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND,
};
