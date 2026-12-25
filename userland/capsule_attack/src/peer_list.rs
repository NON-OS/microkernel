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

//! A send to a service the capabilities of the capsule admit but its signed IPC
//! peer list leaves out (INT-2026-001). The window manager takes IPC alone,
//! which this capsule holds, so only the list can refuse it. It is addressed
//! by its port, which its Capsule.mk fixes: a lookup of a name off the list
//! answers ENOENT, and this capsule code names no service it may not reach
//! (nonos-ci/ipc_peers.py).

use nonos_libc::mk_syscall_raw as raw;

use crate::codes::MISD;
use crate::line::verdict;

/// The service port of the window manager (userland/capsule_wm/Capsule.mk).
const WM_PORT: u64 = 4330;

pub fn peer_escape() {
    let msg = [0u8; 16];
    let rc = raw(MISD, [WM_PORT, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0]);
    verdict(
        b"cap-escape",
        b"a service off its signed peer list, by port with IPC alone, MkIpcSend",
        rc,
    );
}

/// How often `peer_repeat` makes the send: enough for the first count the
/// kernel says of a line (src/sys/serial/cap_deny_repeat.rs).
const REPEATS: usize = 10;

/// The send of `peer_escape` again, ten times, as a capsule looping on a
/// refusal would. Each is refused; the kernel has already said its line, so
/// beside this attempt it says only the count, once.
pub fn peer_repeat() {
    let msg = [0u8; 16];
    let mut rc = -1;
    for _ in 0..REPEATS {
        rc = raw(MISD, [WM_PORT, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0]);
        if rc >= 0 {
            break;
        }
    }
    verdict(b"cap-escape", b"the same send off its signed peer list 10 times, MkIpcSend", rc);
}
