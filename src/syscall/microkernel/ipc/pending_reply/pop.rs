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

//! `pop` takes the pending entry whose token matches the request the server
//! dequeued last, not the queue front, and sets `served` to 0 so a second
//! reply to the same request finds nothing.

use alloc::string::String;

use super::served::redirect;
use super::state::PENDING;

pub(in crate::syscall::microkernel::ipc) fn pop(server_pid: u32) -> Option<(u32, String, u64)> {
    // Pop the entry whose token matches the request this server dequeued
    // last, never the positional front. Kernel-side senders push no entry but
    // their requests still occupy the inbox of the server, so front-popping paired
    // the reply of some capsule caller with whatever request happened to precede
    // it. A server answering a kernel request finds no match here, and the
    // send path drops that reply as addressed to nobody, which is what it is.
    redirect(&mut PENDING.lock(), server_pid)
}
