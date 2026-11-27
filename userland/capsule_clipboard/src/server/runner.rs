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

use alloc::vec;
use nonos_libc::{mk_ipc_recv_from, mk_ipc_reply, mk_time_millis, mk_yield};

use super::handlers::{at_hand, route, Caller};
use super::sender::{focused_owner, group_of, shell_pid};
use crate::protocol::{DEFAULT_IDLE_TIMEOUT_MS, IPC_PAYLOAD_MAX, MAX_DEPTH, MAX_TOTAL_BYTES};
use crate::state::Clipboard;

const SERVICE_PORT: u64 = 4414;
const RECV_TIMEOUT_MS: u64 = 0;

pub fn run() -> ! {
    let now = read_time();
    let mut clipboard = Clipboard::new(MAX_DEPTH, MAX_TOTAL_BYTES, DEFAULT_IDLE_TIMEOUT_MS, now);
    let mut in_buf = vec![0u8; IPC_PAYLOAD_MAX];
    let mut out_buf = vec![0u8; IPC_PAYLOAD_MAX];
    loop {
        clipboard.expire_if_idle(read_time());
        let mut sender_pid = 0u32;
        let received = mk_ipc_recv_from(
            SERVICE_PORT,
            in_buf.as_mut_ptr(),
            in_buf.len(),
            RECV_TIMEOUT_MS,
            &mut sender_pid,
        );
        if received <= 0 || sender_pid == 0 {
            mk_yield();
            continue;
        }
        let now = read_time();
        let payload = &in_buf[..received as usize];
        let group = group_of(sender_pid).unwrap_or(0);
        let mut ask = || {
            let focused = focused_owner().and_then(group_of);
            let shell = shell_pid().and_then(group_of);
            at_hand(group, focused, shell)
        };
        let mut caller = Caller { group, at_hand: &mut ask };
        let n = route(&mut clipboard, payload, &mut out_buf, now, &mut caller);
        if n > 0 {
            let _ = mk_ipc_reply(sender_pid, out_buf.as_ptr(), n);
        }
    }
}

fn read_time() -> u64 {
    let raw = mk_time_millis();
    if raw < 0 {
        return 0;
    }
    raw as u64
}
