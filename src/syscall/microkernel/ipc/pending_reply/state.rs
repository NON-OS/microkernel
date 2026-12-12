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

//! Pending reply state: the `PENDING` map of per-server caller queues, each
//! with the token its server dequeued last (queue.rs).

use spin::Mutex;

use super::queue::Queues;

// Each pending entry is the pid of the caller, its reply inbox, the call
// correlation token and whether the server has dequeued it (entry.rs).
// Carrying the caller per-call token lets the redirect-reply path (a service
// replying via `mk_ipc_send` to its own fixed reply endpoint) stamp the reply
// with the correlation the caller waits on, so the caller can reject a forged
// reply (which can only ever carry correlation 0). The pid rides alongside so
// that same path can wake the caller once the reply is enqueued: a service
// reply inbox is owned by pid 0, so the wake of the router is skipped for it.
//
// Position in the queue cannot pair a reply with its caller: kernel-side
// senders push no pending entry but their requests still occupy the inbox of
// the server. So each queue keeps `served`, the token its own server took
// last, keyed by that exact pid: a receive by any other thread, whatever its
// pid, never reads or writes it (served.rs).
pub(super) static PENDING: Mutex<Queues> = Mutex::new(Queues::new());
