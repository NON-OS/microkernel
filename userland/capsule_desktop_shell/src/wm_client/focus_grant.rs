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

//! Grant one process focus at the window manager (its OP_FOCUS_GRANT, which
//! it takes from the shell alone): a running app by pid, or an instance about
//! to start by the name of its app. Sent only just after a person press
//! (state/person_input.rs), right before the shell wakes or starts the app.

use core::ptr;

use nonos_libc::{mk_ipc_call_timeout, mk_service_lookup, mk_uptime_ms};

use crate::protocol::read_i32;
use crate::state::person_input;

const MAGIC: u32 = 0x4E57_4D50;
const VERSION: u16 = 1;
const HDR_LEN: usize = 20;
const STATUS_LEN: usize = 4;
const OP: u16 = 0x0013;
/// The longest app name the window manager matches.
const NAME_MAX: usize = 24;
const REPLY_TIMEOUT_MS: u64 = 250;

/// Grant the running process `pid`. Whether the window manager took it.
pub fn grant_running(pid: u32) -> bool {
    pid != 0 && send(pid, &[])
}

/// Grant the next instance of `service` to start. Whether it was taken.
pub fn grant_starting(service: &[u8]) -> bool {
    !service.is_empty() && service.len() <= NAME_MAX && send(0, service)
}

fn send(pid: u32, name: &[u8]) -> bool {
    if !person_input::recent(mk_uptime_ms()) {
        return false;
    }
    let mut port = 0u32;
    let wm = b"wm";
    if mk_service_lookup(wm.as_ptr(), wm.len(), &mut port, ptr::null_mut()) != 0 || port == 0 {
        return false;
    }
    let body_len = 4 + name.len();
    let mut tx = [0u8; HDR_LEN + 4 + NAME_MAX];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&OP.to_le_bytes());
    tx[16..20].copy_from_slice(&(body_len as u32).to_le_bytes());
    tx[20..24].copy_from_slice(&pid.to_le_bytes());
    tx[24..24 + name.len()].copy_from_slice(name);
    let mut rx = [0u8; HDR_LEN + STATUS_LEN];
    let n = HDR_LEN + body_len;
    let rc = mk_ipc_call_timeout(port as u64, tx.as_ptr(), n, rx.as_mut_ptr(), rx.len(), REPLY_TIMEOUT_MS);
    rc >= (HDR_LEN + STATUS_LEN) as i64 && read_i32(&rx, HDR_LEN) == Some(0)
}
