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

//! `sys_ipc_reply`: copies the reply in, takes the authorizing pending entry
//! for the reply inbox of the destination, stamps its correlation token and
//! delivers it; with no entry owed the reply is dropped.

extern crate alloc;

use crate::ipc::nonos_channel::IpcMessage;
use crate::process::current_pid;
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_NOMEM};

use super::payload_in::copy_in;
use super::pending_reply;
use super::reply_deliver::deliver;
use super::reply_inbox;
use crate::syscall::microkernel::stack_name::StackName;

pub fn sys_ipc_reply(dest_pid: u64, buf: u64, len: usize) -> i64 {
    if len == 0
        || len > crate::ipc::channel::MAX_MESSAGE_SIZE
        || dest_pid == 0
        || dest_pid > u32::MAX as u64
    {
        return ERRNO_INVAL;
    }
    let data = match copy_in(buf, len) {
        Ok(data) => data,
        Err(e) => return e,
    };
    let caller_pid = current_pid().unwrap_or(0);
    let dest = reply_inbox::for_pid(dest_pid as u32);
    // The token comes from the pending entry that authorizes this reply: the
    // request this server dequeued last when it is that of this caller, else the
    // caller oldest (pending_reply/reply_rule.rs).
    let Some(token) = pending_reply::take_for_reply(caller_pid, &dest) else {
        // Dropped with 0 to the server: noted for a starved call to say.
        super::call::undelivered(caller_pid, super::call::Undelivered::NoEntry);
        return 0;
    };
    let from = StackName::proc(caller_pid);
    let mut msg = match IpcMessage::new(from.as_str(), &dest, &data) {
        Ok(msg) => msg,
        Err(_) => return ERRNO_NOMEM,
    };
    msg.correlation = token;
    let rc = deliver(caller_pid, dest_pid, &dest, msg);
    if rc < 0 {
        super::call::undelivered(caller_pid, super::call::Undelivered::Errno(rc));
    }
    rc
}
