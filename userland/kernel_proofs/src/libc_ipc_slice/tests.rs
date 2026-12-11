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

//! Each slice call hands the kernel exactly its own slices: every pointer
//! with the length of that slice, in the slots the raw wrapper uses.

use super::ipc::recv_req::IpcReqMeta;
use super::ipc::slice::{ipc_call, ipc_reply, ipc_reply_to, ipc_send, ipc_send_to_pid};
use super::ipc::slice_recv::{ipc_recv, ipc_recv_from, ipc_recv_req};
use super::syscall::*;

fn at<T>(x: &T) -> u64 {
    x as *const T as u64
}

#[test]
fn the_sends_and_replies_pass_one_slice_read_only() {
    let msg = [7u8; 40];
    let (p, n) = (msg.as_ptr() as u64, msg.len() as u64);
    ipc_send(9, &msg);
    assert_eq!(last(), (N_MK_IPC_SEND, [9, p, n, 0, 0, 0]));
    ipc_send_to_pid(12, &msg);
    assert_eq!(last(), (N_MK_IPC_SEND_TO_PID, [12, p, n, 0, 0, 0]));
    ipc_reply(12, &msg);
    assert_eq!(last(), (N_MK_IPC_REPLY, [12, p, n, 0, 0, 0]));
    ipc_reply_to(0xABCD, &msg);
    assert_eq!(last(), (N_MK_IPC_REPLY_TO, [0xABCD, p, n, 0, 0, 0]));
}

#[test]
fn a_call_passes_each_buffer_with_its_own_length() {
    let req = [1u8; 16];
    let mut resp = [0u8; 300];
    ipc_call(5, &req, &mut resp, 250);
    let want = [5, req.as_ptr() as u64, 16, resp.as_ptr() as u64, 300, 250];
    assert_eq!(last(), (N_MK_IPC_CALL, want));
}

#[test]
fn the_receives_name_only_the_callers_own_buffers() {
    let mut buf = [0u8; 64];
    let (b, n) = (buf.as_ptr() as u64, 64);
    ipc_recv(3, &mut buf, 10);
    assert_eq!(last(), (N_MK_IPC_RECV, [3, b, n, 10, 0, 0]));
    let (mut sender, mut queued) = (0u32, 0u64);
    ipc_recv_from(3, &mut buf, 10, &mut sender, None);
    assert_eq!(last(), (N_MK_IPC_RECV_FROM, [3, b, n, 10, at(&sender), 0]));
    ipc_recv_from(3, &mut buf, 10, &mut sender, Some(&mut queued));
    assert_eq!(last(), (N_MK_IPC_RECV_FROM, [3, b, n, 10, at(&sender), at(&queued)]));
    let mut meta = IpcReqMeta::default();
    ipc_recv_req(3, &mut buf, 10, &mut meta);
    assert_eq!(last(), (N_MK_IPC_RECV_REQ, [3, b, n, 10, at(&meta), 24]));
}
