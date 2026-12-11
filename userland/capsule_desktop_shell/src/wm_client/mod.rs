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

#[cfg(feature = "desktop-dock")]
mod bottom_band_set;
mod focus_grant;
mod lifecycle_subscribe;
mod window_close;
mod window_open;

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::mk_ipc_call_timeout;

#[cfg(feature = "desktop-dock")]
pub use bottom_band_set::bottom_band_set;
pub use focus_grant::{grant_running, grant_starting};
pub use lifecycle_subscribe::lifecycle_subscribe;
pub use window_close::window_close;
pub use window_open::window_open;

const MAGIC: u32 = 0x4E57_4D50;
const VERSION: u16 = 1;
const HDR_LEN: usize = 20;
const STATUS_LEN: usize = 4;
const OP_HEALTHCHECK: u16 = 0x0001;
const REPLY_TIMEOUT_MS: u64 = 250;

pub fn healthcheck(port: u32, request_id: u32) -> Result<i32, &'static str> {
    let mut tx = Vec::with_capacity(HDR_LEN);
    tx.extend_from_slice(&MAGIC.to_le_bytes());
    tx.extend_from_slice(&VERSION.to_le_bytes());
    tx.extend_from_slice(&OP_HEALTHCHECK.to_le_bytes());
    tx.extend_from_slice(&0u16.to_le_bytes());
    tx.extend_from_slice(&0u16.to_le_bytes());
    tx.extend_from_slice(&request_id.to_le_bytes());
    tx.extend_from_slice(&0u32.to_le_bytes());
    let mut rx = vec![0u8; HDR_LEN + STATUS_LEN];
    let rc = mk_ipc_call_timeout(
        port as u64,
        tx.as_ptr(),
        tx.len(),
        rx.as_mut_ptr(),
        rx.len(),
        REPLY_TIMEOUT_MS,
    );
    if rc < (HDR_LEN + STATUS_LEN) as i64 {
        return Err("wm call failed");
    }
    let bytes: [u8; 4] = match rx[HDR_LEN..HDR_LEN + STATUS_LEN].try_into() {
        Ok(b) => b,
        Err(_) => return Err("wm short response"),
    };
    Ok(i32::from_le_bytes(bytes))
}
