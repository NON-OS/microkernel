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

// NONOS pal fatal line: a line said just before std aborts, where this
// process may say it. On serial with MkDebug when it holds Debug, else as
// stdout with MkStdoutWrite when it holds IPC, else nowhere. A call the
// signed manifest does not declare ends the process with SIGSYS, so calling
// MkDebug without Debug lost the line and the abort that was to follow it
// alike. MkGetPid and MkCapCheck, which ask, need only a valid token, which
// every process holds.

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const N_MK_DEBUG: i64 = tag4(b"MDBG");
const N_MK_STDOUT_WRITE: i64 = tag4(b"MSOW");
const N_MK_GETPID: i64 = tag4(b"MGPD");
const N_MK_CAP_CHECK: i64 = tag4(b"MCCK");
/// Capability::IPC and Capability::Debug.
const IPC: u64 = 1 << 3;
const DEBUG: u64 = 1 << 8;

fn holds(cap: u64) -> bool {
    // SAFETY: MGPD and MCCK take only integers and write nothing back.
    unsafe {
        let pid = super::trap::trap(N_MK_GETPID, 0, 0, 0, 0, 0, 0);
        pid > 0 && super::trap::trap(N_MK_CAP_CHECK, pid as u64, cap, 0, 0, 0, 0) == 1
    }
}

pub fn say(msg: &[u8]) {
    let call = if holds(DEBUG) {
        N_MK_DEBUG
    } else if holds(IPC) {
        N_MK_STDOUT_WRITE
    } else {
        return;
    };
    // SAFETY: both calls copy the (pointer, length) bytes out of the buffer
    // and never write back into it.
    unsafe {
        super::trap::trap(call, msg.as_ptr() as u64, msg.len() as u64, 0, 0, 0, 0);
    }
}
