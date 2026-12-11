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
//! to start by the name of its app. Sent only while the shell handles a person
//! press or the request of another process for an open, once each
//! (state/person_input.rs), right before it wakes or starts the app.

use core::ptr;

use nonos_libc::{mk_ipc_call_timeout, slice::service::service_lookup_into};

use crate::protocol::read_i32;
use crate::state::person_input;

use super::{HDR_LEN, MAGIC, STATUS_LEN, VERSION};
/// OP_FOCUS_GRANT, for an open the press of a person caused.
const OP_PRESS: u16 = 0x0013;
/// OP_FOCUS_GRANT_PASSED, for an open another process asked for: held only
/// on the pass of the focus holder.
const OP_PASSED: u16 = 0x0015;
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
    // The grant of a request opens its body with the pid of the requester, whose pass
    // the window manager checks.
    let (op, requester) = match person_input::take() {
        Some(person_input::Cause::Press) => (OP_PRESS, None),
        Some(person_input::Cause::Request(by)) => (OP_PASSED, Some(by)),
        None => return false,
    };
    let mut port = 0u32;
    let wm = b"wm";
    if service_lookup_into(wm.as_ref(), Some(&mut port), None) != 0 || port == 0 {
        return false;
    }
    let lead = if requester.is_some() { 4 } else { 0 };
    let body_len = lead + 4 + name.len();
    let mut tx = [0u8; HDR_LEN + 8 + NAME_MAX];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&op.to_le_bytes());
    tx[16..20].copy_from_slice(&(body_len as u32).to_le_bytes());
    if let Some(by) = requester {
        tx[20..24].copy_from_slice(&by.to_le_bytes());
    }
    let at = HDR_LEN + lead;
    tx[at..at + 4].copy_from_slice(&pid.to_le_bytes());
    tx[at + 4..at + 4 + name.len()].copy_from_slice(name);
    let mut rx = [0u8; HDR_LEN + STATUS_LEN];
    let n = HDR_LEN + body_len;
    let rc = mk_ipc_call_timeout(port as u64, tx.as_ptr(), n, rx.as_mut_ptr(), rx.len(), REPLY_TIMEOUT_MS);
    rc >= (HDR_LEN + STATUS_LEN) as i64 && read_i32(&rx, HDR_LEN) == Some(0)
}
