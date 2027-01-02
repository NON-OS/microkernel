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

//! Receiving one NNET request, waiting at most `wait_ms` (0: until one
//! comes), and answering it.

use nonos_libc::{ipc_recv_from, ipc_reply, mk_uptime_ms};

use crate::nic::{Nic, ETH_FRAME_MAX};
use crate::nnet::{answer, decode, status, Request, Stats, E_INVAL, HDR_LEN};
use nonos_mac::resend::Kept;

const SERVICE_INBOX: u64 = 0;

/// A clock that cannot be read counts as past any time waited for.
pub(super) fn uptime() -> u64 {
    u64::try_from(mk_uptime_ms()).unwrap_or(u64::MAX)
}

pub(super) fn serve_one<N: Nic>(
    rx: &mut [u8],
    tx: &mut [u8],
    wait_ms: u64,
    me: u32,
    nic: Option<&mut N>,
    state: (&mut Stats, &mut Kept<ETH_FRAME_MAX>),
) {
    let mut from = 0u32;
    let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], wait_ms, &mut from, None);
    // Sender 0 is a delivery from the kernel itself, which has no one to
    // answer. A reply that found no waiter comes back to this inbox; what
    // this capsule sent itself (`me`, read back by its service name, as
    // MkGetPid needs CoreExec) is dropped, never answered.
    if n <= 0 || from == 0 || from == me {
        return;
    }
    state.0.held.tell(uptime());
    let n = (n as usize).min(rx.len());
    let len = match decode(&rx[..n]) {
        Some(req) => answer(nic, state, &req, &rx[HDR_LEN..n], tx),
        None => {
            let none = Request { op: 0, flags: 0, request_id: 0, payload_len: 0 };
            status(tx, &none, E_INVAL)
        }
    };
    let _ = ipc_reply(from, &tx[..len]);
}
