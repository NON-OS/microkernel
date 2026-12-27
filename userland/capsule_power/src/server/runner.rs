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

//! The serving loop on the power port: each request read with its
//! sender, routed, and answered.

use alloc::vec;

use nonos_libc::{ipc_recv_from, ipc_reply};

use super::handlers::route;
use crate::off::rule::{Caller, OFF_ASKERS};
use crate::off::who::classify;
use crate::protocol::IPC_PAYLOAD_MAX;
use crate::state::PowerState;

const SERVICE_PORT: u64 = 4448;
const RECV_TIMEOUT_MS: u64 = 0;

pub fn run() -> ! {
    let mut in_buf = vec![0u8; IPC_PAYLOAD_MAX];
    let mut out_buf = vec![0u8; IPC_PAYLOAD_MAX];
    let mut state = PowerState::new();
    loop {
        let mut sender_pid = 0u32;
        let received =
            ipc_recv_from(SERVICE_PORT, &mut in_buf[..], RECV_TIMEOUT_MS, &mut sender_pid, None);
        if !nonos_libc::recv_ready(received) || sender_pid == 0 {
            continue;
        }
        let req = &in_buf[..received as usize];
        // The sender is the pid the kernel stamped; the request is not read.
        let from = classify(|s| super::caller::runs(sender_pid, s));
        let from_shell = from == Caller::Shell;
        let asker = OFF_ASKERS.iter().any(|s| super::caller::runs(sender_pid, s));
        // `power` and `power.off` share this inbox: a POFF frame is the
        // shell power-off, anything else is the `power` protocol.
        let n = if crate::off::wire::is_poff(req) {
            crate::off::requested(req, from_shell, &mut out_buf)
        } else {
            route(&mut state, req, (from, asker), &mut out_buf)
        };
        if n > 0 {
            let _ = ipc_reply(sender_pid, &out_buf[..n]);
        }
    }
}
