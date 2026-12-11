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

//! Messages over the bus or a channel: a holder posts one to the host
//! and takes the next the host sent it.

use crate::arch::{
    hv_vmbus_post, hv_vmbus_post_channel, hv_vmbus_recv, hv_vmbus_recv_channel, HV_MESSAGE_BYTES,
};
use crate::hardware::broker::dma_covers;
use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_FAULT, ERRNO_INVAL};
use crate::usercopy::{copy_from_user, copy_to_user};

use super::{caller, errno, settle_retires, Caller, PAYLOAD_MAX};

/// On the root, one of the messages of the bus on `connection`. On a channel
/// record, one of the messages of its own channel, `connection` 0: the kernel
/// posts it on the connection of the bus.
pub fn sys_hv_post(device_id: u64, connection: u64, ty: u64, buf: u64, len: u64) -> i64 {
    let who = match caller(device_id) {
        Ok(c) => c,
        Err(e) => return e,
    };
    let (Ok(connection), Ok(ty)) = (u32::try_from(connection), u32::try_from(ty)) else {
        return ERRNO_INVAL;
    };
    let len = match usize::try_from(len) {
        Ok(n) if n <= PAYLOAD_MAX => n,
        _ => return ERRNO_INVAL,
    };
    let mut payload = [0u8; PAYLOAD_MAX];
    if copy_from_user(buf, &mut payload[..len]).is_err() {
        return ERRNO_FAULT;
    }
    let payload = &payload[..len];
    let posted = match who {
        Caller::Core(pid) => {
            hv_vmbus_post(connection, ty, payload, |gpa| dma_covers(pid, device_id, gpa))
        }
        Caller::Channel(_) if connection != 0 => return ERRNO_INVAL,
        Caller::Channel(pid) => {
            hv_vmbus_post_channel(device_id, ty, payload, |gpa| dma_covers(pid, device_id, gpa))
        }
    };
    match posted {
        Ok(()) => 0,
        Err(e) => errno(e),
    }
}

/// The oldest message for the caller, header and payload, into `out` (256
/// bytes): its length, or -EAGAIN when none waits. On the root, the core;
/// on the record of a channel, the answers of the host for that channel.
pub fn sys_hv_recv(device_id: u64, out: u64) -> i64 {
    let who = match caller(device_id) {
        Ok(c) => c,
        Err(e) => return e,
    };
    let mut m = [0u8; HV_MESSAGE_BYTES];
    let got = match who {
        Caller::Core(_) => hv_vmbus_recv(&mut m),
        Caller::Channel(_) => hv_vmbus_recv_channel(device_id, &mut m),
    };
    settle_retires();
    let Some(n) = got else { return ERRNO_AGAIN };
    if copy_to_user(out, &m[..n]).is_err() {
        return ERRNO_FAULT;
    }
    n as i64
}
