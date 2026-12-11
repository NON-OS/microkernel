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


use nonos_libc::{mk_ipc_call_timeout, slice::service::service_lookup_into};

const WM_MAGIC: u32 = 0x4E57_4D50;
const WM_VERSION: u16 = 1;
const OP_QUERY_FOCUS: u16 = 0x000D;
const HDR_LEN: usize = 20;
const TIMEOUT_MS: u64 = 150;

/// The pid that owns the focused window, as the window manager answers;
/// None when nothing has focus or it does not answer in time, which
/// refuses an op that needs the caller at hand.
pub fn focused_owner() -> Option<u32> {
    let name = b"wm";
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid)) < 0 || port == 0 {
        return None;
    }
    let mut tx = [0u8; HDR_LEN];
    tx[0..4].copy_from_slice(&WM_MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&WM_VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&OP_QUERY_FOCUS.to_le_bytes());
    let mut rx = [0u8; HDR_LEN + 4 + 8];
    let rc = mk_ipc_call_timeout(u64::from(port), tx.as_ptr(), tx.len(), rx.as_mut_ptr(), rx.len(), TIMEOUT_MS);
    if rc < rx.len() as i64 || rx[0..4] != WM_MAGIC.to_le_bytes() || rx[HDR_LEN..HDR_LEN + 4] != [0; 4] {
        return None;
    }
    let owner = u32::from_le_bytes([rx[24], rx[25], rx[26], rx[27]]);
    (owner != 0).then_some(owner)
}
