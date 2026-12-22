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

//! One request waited for, up to a bound, and answered.

use nonos_libc::ipc_recv_from;

use crate::protocol::{parse, refused, E_INVAL};
use crate::server::dispatch::dispatch;
use crate::server::respond;
use crate::state::State;

const SERVICE_INBOX: u64 = 0;

/// Wait up to `wait_ms` (1 or more: 0 waits for good) for one request, and
/// answer it.
pub fn pump_once(state: &mut State, rx: &mut [u8], tx: &mut [u8], wait_ms: u64) -> bool {
    let mut sender_pid = 0u32;
    let n = ipc_recv_from(SERVICE_INBOX, &mut rx[..], wait_ms, &mut sender_pid, None);
    if !nonos_libc::recv_ready(n) || sender_pid == 0 {
        return false;
    }
    let Some((req, body)) = parse(&rx[..n as usize]) else {
        let _ = respond::status(sender_pid, &refused(&rx[..n as usize]), E_INVAL, tx);
        return true;
    };
    dispatch(state, sender_pid, req, body, tx);
    true
}
