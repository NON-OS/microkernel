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

//! MkWorkbenchOf: what the keyring asks the kernel about the process that
//! sent it a request (src/syscall/microkernel/workbench_of.rs). Only the
//! the endpoint of keyring may call this; anyone else gets EPERM.

use crate::syscall::{call_raw, N_MK_WORKBENCH_OF};

/// The answer of the kernel: the id of the workbench (0 when the caller has none),
/// its identity (ids restart every boot, identities do not repeat), and
/// whether the named host is granted.
pub struct WorkbenchOf {
    pub id: u64,
    pub identity: [u8; 16],
    pub granted: bool,
}

const REPLY_LEN: usize = 25;

/// Ask about `pid`, for `host` (empty asks with no host named). The result
/// is the kernel answer, or a negative errno (EPERM, EINVAL, EFAULT).
pub fn mk_workbench_of(pid: u32, host: &[u8]) -> Result<WorkbenchOf, i64> {
    let mut reply = [0u8; REPLY_LEN];
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    let r = unsafe {
        call_raw(
            N_MK_WORKBENCH_OF,
            [
                u64::from(pid),
                host.as_ptr() as u64,
                host.len() as u64,
                reply.as_mut_ptr() as u64,
                0,
                0,
            ],
        )
    };
    if r != 0 {
        return Err(r);
    }
    let (mut id, mut identity) = ([0u8; 8], [0u8; 16]);
    id.copy_from_slice(&reply[..8]);
    identity.copy_from_slice(&reply[8..24]);
    Ok(WorkbenchOf { id: u64::from_le_bytes(id), identity, granted: reply[24] != 0 })
}
