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

//! The installer: its port and pid, and one `OP_LOAD_BY_NAME` of
//! `stage_pad` (`capsule_installer` `protocol/types.rs`, `load_by_name.rs`).

use nonos_libc::ipc_call;
use nonos_libc::slice::service::service_lookup_into;

/// The image of 16 MiB of the stage lane (`userland/capsule_stage_pad`).
pub const PAD: &[u8] = b"stage_pad";
const OP_LOAD_BY_NAME: u16 = 4;
const HDR: usize = 8;

/// The port and the pid of the installer, or None in an image without one.
pub fn installer() -> Option<(u64, u32)> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(b"installer", Some(&mut port), Some(&mut pid));
    (rc >= 0 && port != 0 && pid != 0).then_some((u64::from(port), pid))
}

/// One load of `name`, the caps of its manifest asked and no argument,
/// waited for at most `wait_ms`: the answer of the call, whatever it is.
pub fn load(port: u64, name: &[u8], wait_ms: u64) -> i64 {
    // seq(4) | op(2) | 0(2) | requested_caps(8), 0 for the manifest set |
    // name_len(1) | name.
    let mut req = [0u8; HDR + 9 + 16];
    let Some(len) = u8::try_from(name.len()).ok().filter(|&n| usize::from(n) <= 16) else {
        return -22;
    };
    req[..4].copy_from_slice(&1u32.to_le_bytes());
    req[4..6].copy_from_slice(&OP_LOAD_BY_NAME.to_le_bytes());
    req[HDR + 8] = len;
    let end = HDR + 9 + name.len();
    req[HDR + 9..end].copy_from_slice(name);
    let mut back = [0u8; 32];
    ipc_call(port, &req[..end], &mut back, wait_ms)
}
